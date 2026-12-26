use mdns_sd::{DaemonStatus, HostnameResolutionEvent, ServiceDaemon};
use printer_core::Error;
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};

pub(super) fn local(host: &str, port: u16, deadline: Instant) -> Result<Vec<SocketAddr>, Error> {
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .ok_or(Error::TimedOut)?;
    let query_deadline = deadline - (remaining / 4).min(Duration::from_millis(200));
    let daemon = ServiceDaemon::new().map_err(|_| Error::Unavailable)?;
    let result = (|| {
        let hostname = format!("{}.", host.trim_end_matches('.').to_ascii_lowercase());
        let receiver = daemon
            .resolve_hostname(
                &hostname,
                Some(remaining.as_millis().min(u64::MAX as u128) as u64),
            )
            .map_err(|_| Error::Unavailable)?;
        loop {
            let wait = query_deadline
                .checked_duration_since(Instant::now())
                .ok_or(Error::TimedOut)?;
            match receiver.recv_timeout(wait) {
                Ok(HostnameResolutionEvent::AddressesFound(_, addresses)) => {
                    let result = candidates(addresses.iter().map(|ip| ip.to_ip_addr()), port);
                    if !result.is_empty() {
                        return Ok(result);
                    }
                }
                Ok(HostnameResolutionEvent::SearchTimeout(_)) => return Err(Error::TimedOut),
                Ok(HostnameResolutionEvent::SearchStopped(_))
                | Err(mdns_sd::RecvTimeoutError::Disconnected) => return Err(Error::Unavailable),
                Err(mdns_sd::RecvTimeoutError::Timeout) => return Err(Error::TimedOut),
                Ok(_) => {}
            }
        }
    })();
    let stopped = daemon
        .shutdown()
        .map_err(|_| Error::Unavailable)
        .and_then(|receiver| {
            match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(DaemonStatus::Shutdown) => Ok(()),
                Err(mdns_sd::RecvTimeoutError::Timeout) => Err(Error::TimedOut),
                _ => Err(Error::Unavailable),
            }
        });
    result.and_then(|addresses| stopped.map(|()| addresses))
}

fn candidates(addresses: impl Iterator<Item = std::net::IpAddr>, port: u16) -> Vec<SocketAddr> {
    let mut result: Vec<_> = addresses
        // shortcut: IPv6 link-local memerlukan scope interface; perluas saat mendukung zone ID.
        .filter(|ip| {
            !ip.is_unspecified()
                && !ip.is_multicast()
                && !matches!(ip, std::net::IpAddr::V6(v) if v.is_unicast_link_local())
        })
        .take(16)
        .map(|ip| SocketAddr::new(ip, port))
        .collect();
    result.sort();
    result.dedup();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_unusable_addresses_and_bounds_candidates_without_network() {
        let addresses = [
            "0.0.0.0",
            "::",
            "224.0.0.251",
            "ff02::fb",
            "fe80::1",
            "192.0.2.1",
            "2001:db8::1",
            "192.0.2.1",
        ];
        let result = candidates(addresses.iter().map(|s| s.parse().unwrap()), 631);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|a| a.port() == 631));
        assert!(candidates(std::iter::empty(), 631).is_empty());
        let addresses =
            (1..100).map(|v| std::net::IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, v)));
        assert_eq!(candidates(addresses, 631).len(), 16);
        assert_eq!(
            local("unused.local", 631, Instant::now() - Duration::from_secs(1)),
            Err(Error::TimedOut)
        );
    }
}
