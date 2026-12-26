use std::{
    collections::BTreeMap,
    net::IpAddr,
    thread,
    time::{Duration, Instant},
};

use mdns_sd::{DaemonEvent, DaemonStatus, ServiceDaemon, ServiceEvent, TryRecvError};
use printer_core::{
    Capabilities, DeviceId, DiscoveryProvider, Endpoint, Error, Printer, PrinterStatus, Timeout,
};

const SERVICES: [&str; 2] = ["_ipp._tcp.local.", "_ipps._tcp.local."];
const MAX_SERVICES: usize = 1024;

pub struct MdnsDiscovery;

impl DiscoveryProvider for MdnsDiscovery {
    fn discover(&self, timeout: Timeout) -> Result<Vec<Printer>, Error> {
        let start = Instant::now();
        let deadline = start
            .checked_add(timeout.duration())
            .ok_or(Error::InvalidTimeout)?;
        let cleanup_budget = (timeout.duration() / 4).min(Duration::from_millis(200));
        let browse_deadline = deadline - cleanup_budget;
        let daemon = ServiceDaemon::new().map_err(|_| Error::Unavailable)?;
        let result = (|| {
            let monitor = daemon.monitor().map_err(|_| Error::Unavailable)?;
            let receivers = SERVICES
                .iter()
                .map(|ty| daemon.browse(ty).map_err(|_| Error::Unavailable))
                .collect::<Result<Vec<_>, _>>()?;
            let mut found = Advertisements::default();
            if Instant::now() >= browse_deadline {
                return Err(Error::TimedOut);
            }
            while Instant::now() < browse_deadline {
                // Batas batch mencegah banjir event menunda deadline dan kanal lainnya.
                for _ in 0..64 {
                    match monitor.try_recv() {
                        Ok(DaemonEvent::Error(_)) | Err(TryRecvError::Disconnected) => {
                            return Err(Error::Unavailable);
                        }
                        Err(TryRecvError::Empty) => break,
                        Ok(_) => {}
                    }
                }
                for receiver in &receivers {
                    for _ in 0..64 {
                        if Instant::now() >= browse_deadline {
                            break;
                        }
                        match receiver.try_recv() {
                            Ok(ServiceEvent::ServiceResolved(service)) => {
                                let path = service
                                    .get_property_val("rp")
                                    .flatten()
                                    .and_then(|v| std::str::from_utf8(v).ok())
                                    .map(str::to_owned);
                                found.resolve(Advertisement {
                                    service_type: service.ty_domain.clone(),
                                    fullname: service.fullname.clone(),
                                    host: service.host.clone(),
                                    port: service.port,
                                    addresses: service
                                        .addresses
                                        .iter()
                                        .map(|ip| ip.to_ip_addr())
                                        .collect(),
                                    path,
                                })?;
                            }
                            Ok(ServiceEvent::ServiceRemoved(_, fullname)) => {
                                found.remove(&fullname)
                            }
                            Ok(ServiceEvent::SearchStopped(_))
                            | Err(TryRecvError::Disconnected) => return Err(Error::Unavailable),
                            Err(TryRecvError::Empty) => break,
                            Ok(_) => {}
                        }
                    }
                }
                thread::sleep(
                    browse_deadline
                        .saturating_duration_since(Instant::now())
                        .min(Duration::from_millis(10)),
                );
            }
            if monitor
                .try_iter()
                .take(64)
                .any(|event| matches!(event, DaemonEvent::Error(_)))
            {
                return Err(Error::Unavailable);
            }
            Ok(found.printers())
        })();
        // Selalu hentikan worker, termasuk jika setup atau pengolahan event gagal.
        let stopped = daemon
            .shutdown()
            .map_err(|_| Error::Unavailable)
            .and_then(|receiver| {
                match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Ok(DaemonStatus::Shutdown) => Ok(()),
                    Ok(_) => Err(Error::Unavailable),
                    Err(mdns_sd::RecvTimeoutError::Timeout) => Err(Error::TimedOut),
                    Err(mdns_sd::RecvTimeoutError::Disconnected) => Err(Error::Unavailable),
                }
            });
        result.and_then(|printers| stopped.map(|()| printers))
    }
}

struct Advertisement {
    service_type: String,
    fullname: String,
    host: String,
    port: u16,
    addresses: Vec<IpAddr>,
    path: Option<String>,
}

impl Advertisement {
    fn printer(&self) -> Option<Printer> {
        let ty = self.service_type.to_ascii_lowercase();
        let scheme = match ty.as_str() {
            "_ipp._tcp.local." => "ipp",
            "_ipps._tcp.local." => "ipps",
            _ => return None,
        };
        let fullname = self.fullname.to_ascii_lowercase();
        let instance = fullname.strip_suffix(&format!(".{ty}"))?;
        if instance.is_empty()
            || !self
                .addresses
                .iter()
                .any(|ip| !ip.is_unspecified() && !ip.is_multicast())
        {
            return None;
        }
        let path = self.path.as_deref()?;
        if path.is_empty() || path.len() > 1023 {
            return None;
        }
        let path = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        if self.host.ends_with("..") {
            return None;
        }
        let host = self
            .host
            .strip_suffix('.')
            .unwrap_or(&self.host)
            .to_ascii_lowercase();
        let endpoint = Endpoint::parse(&format!("{scheme}://{host}:{}{path}", self.port)).ok()?;
        let id = DeviceId::new(&fullname).ok()?;
        let name = self
            .fullname
            .get(..self.fullname.len() - ty.len() - 1)?
            .to_owned();
        Some(Printer {
            id,
            endpoint,
            name: Some(name),
            make_and_model: None,
            status: PrinterStatus::Unknown(None),
            capabilities: Capabilities::default(),
        })
    }
}

#[derive(Default)]
struct Advertisements(BTreeMap<String, Printer>);

impl Advertisements {
    fn resolve(&mut self, service: Advertisement) -> Result<(), Error> {
        let key = service.fullname.to_ascii_lowercase();
        if let Some(printer) = service.printer() {
            if !self.0.contains_key(&key) && self.0.len() >= MAX_SERVICES {
                return Err(Error::InvalidResponse);
            }
            self.0.insert(key, printer);
        } else {
            self.0.remove(&key);
        }
        Ok(())
    }

    fn remove(&mut self, fullname: &str) {
        self.0.remove(&fullname.to_ascii_lowercase());
    }

    fn printers(self) -> Vec<Printer> {
        let mut endpoints = BTreeMap::new();
        for printer in self.0.into_values() {
            endpoints
                .entry(printer.endpoint.as_str().to_owned())
                .or_insert(printer);
        }
        endpoints.into_values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advertisement() -> Advertisement {
        Advertisement {
            service_type: SERVICES[0].into(),
            fullname: "Printer Uji._ipp._tcp.local.".into(),
            host: "Printer.Example.".into(),
            port: 631,
            addresses: vec!["192.0.2.5".parse().unwrap(), "2001:db8::5".parse().unwrap()],
            path: Some("ipp/queue".into()),
        }
    }

    #[test]
    fn resolves_synthetic_service_with_multiple_addresses() {
        let mut found = Advertisements::default();
        found.resolve(advertisement()).unwrap();
        let printers = found.printers();
        assert_eq!(printers.len(), 1);
        assert_eq!(
            printers[0].endpoint.as_str(),
            "ipp://printer.example:631/ipp/queue"
        );
        assert_eq!(printers[0].name.as_deref(), Some("Printer Uji"));
        assert_eq!(printers[0].status, PrinterStatus::Unknown(None));
        assert_eq!(printers[0].capabilities, Capabilities::default());
    }

    #[test]
    fn updates_deduplicates_and_removes_services_case_insensitively() {
        let mut found = Advertisements::default();
        found.resolve(advertisement()).unwrap();
        let mut duplicate = advertisement();
        duplicate.fullname = duplicate.fullname.to_ascii_uppercase();
        duplicate.path = Some("/ipp/updated".into());
        duplicate.addresses.reverse();
        found.resolve(duplicate).unwrap();
        assert_eq!(found.0.len(), 1);
        assert_eq!(
            found.0.values().next().unwrap().endpoint.as_str(),
            "ipp://printer.example:631/ipp/updated"
        );
        found.remove("PRINTER UJI._IPP._TCP.LOCAL.");
        found.remove("missing._ipp._tcp.local.");
        assert!(found.printers().is_empty());
    }

    #[test]
    fn aliases_share_endpoint_but_ipp_and_ipps_remain_separate() {
        let mut found = Advertisements::default();
        found.resolve(advertisement()).unwrap();
        let mut alias = advertisement();
        alias.fullname = "Alias._ipp._tcp.local.".into();
        found.resolve(alias).unwrap();
        let mut secure = advertisement();
        secure.service_type = SERVICES[1].into();
        secure.fullname = "Secure._ipps._tcp.local.".into();
        found.resolve(secure).unwrap();
        assert_eq!(found.0.len(), 3);
        let printers = found.printers();
        assert_eq!(printers.len(), 2);
        assert!(printers.iter().any(|p| p.endpoint.is_secure()));
        assert!(printers.iter().any(|p| !p.endpoint.is_secure()));
    }

    #[test]
    fn malformed_updates_remove_stale_printers() {
        for path in [
            None,
            Some(""),
            Some("has space"),
            Some("bad%"),
            Some("ipp/print?query"),
            Some("ipp/print\n"),
        ] {
            let mut found = Advertisements::default();
            found.resolve(advertisement()).unwrap();
            let mut invalid = advertisement();
            invalid.path = path.map(str::to_owned);
            found.resolve(invalid).unwrap();
            assert!(found.printers().is_empty());
        }
        for host in ["", "bad_host.", "printer..", "user:secret@printer", "[::1"] {
            let mut invalid = advertisement();
            invalid.host = host.into();
            assert!(invalid.printer().is_none());
        }
        let mut invalid = advertisement();
        invalid.port = 0;
        assert!(invalid.printer().is_none());
        invalid = advertisement();
        invalid.addresses.clear();
        assert!(invalid.printer().is_none());
        invalid = advertisement();
        invalid.addresses = vec!["0.0.0.0".parse().unwrap(), "224.0.0.251".parse().unwrap()];
        assert!(invalid.printer().is_none());
        invalid = advertisement();
        invalid.fullname = "Wrong._http._tcp.local.".into();
        assert!(invalid.printer().is_none());
        invalid = advertisement();
        invalid.service_type = "_http._tcp.local.".into();
        assert!(invalid.printer().is_none());
        invalid = advertisement();
        invalid.fullname = "\x1b[31m._ipp._tcp.local.".into();
        assert!(invalid.printer().is_none());
    }

    #[test]
    fn disappearance_of_alias_preserves_the_other_advertisement() {
        let mut found = Advertisements::default();
        found.resolve(advertisement()).unwrap();
        let mut alias = advertisement();
        alias.fullname = "Alias._ipp._tcp.local.".into();
        found.resolve(alias).unwrap();
        found.remove("Alias._ipp._tcp.local.");
        assert_eq!(found.printers().len(), 1);
    }

    #[test]
    fn empty_result_and_resource_limits() {
        assert!(Advertisements::default().printers().is_empty());
        let mut found = Advertisements::default();
        for i in 0..MAX_SERVICES {
            let mut service = advertisement();
            service.fullname = format!("Synthetic {i}._ipp._tcp.local.");
            found.resolve(service).unwrap();
        }
        assert_eq!(found.resolve(advertisement()), Err(Error::InvalidResponse));
        let impossible = Timeout::new(Duration::MAX).unwrap();
        assert_eq!(
            MdnsDiscovery.discover(impossible),
            Err(Error::InvalidTimeout)
        );
    }
}
