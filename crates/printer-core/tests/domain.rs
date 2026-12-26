use std::{num::NonZeroU32, time::Duration};

use printer_core::*;

#[test]
fn supported_endpoints_preserve_scheme_and_resource() {
    for uri in [
        "ipp://printer.local",
        "ipp://printer.local./",
        "ipp://192.0.2.20:631/ipp/print",
        "ipps://[2001:db8::5]:8631/ipp/print",
        "IPPS://Printer.local/queues/ruang%20kerja",
        "ipp://[::1]/",
    ] {
        let endpoint = Endpoint::parse(uri).unwrap();
        assert_eq!(endpoint.as_str(), uri);
        assert_eq!(endpoint.is_secure(), uri[..4].eq_ignore_ascii_case("ipps"));
    }
}

#[test]
fn invalid_and_unsupported_endpoints_are_rejected() {
    for uri in [
        "",
        "http://printer/",
        "ipp:///ipp/print",
        "ipp://user:secret@printer/",
        "ipp://printer:0/",
        "ipp://printer:65536/",
        "ipp://printer:/",
        "ipp://printer:+631/",
        "ipp://printer:abc/",
        "ipp://bad_host/",
        "ipp://-printer/",
        "ipp://printer../",
        "ipp://999.1.2.3/",
        "ipp://[not-ipv6]/",
        "ipp://[::1]extra/",
        "ipp://::1/",
        "ipp://[fe80::1%25eth0]/",
        "ipp://printer/space here",
        "ipp://printer/\r\n",
        "ipp://printer/é",
        "ipp://printer/\\path",
        "ipp://printer/a?b=1",
        "ipp://printer/a#fragment",
        "ipp://printer?query",
        "ipp://printer/%",
        "ipp://printer/%2",
        "ipp://printer/%gg",
    ] {
        assert_eq!(Endpoint::parse(uri), Err(Error::InvalidEndpoint), "{uri:?}");
    }
    assert!(Endpoint::parse(&format!("ipp://{}/", "a".repeat(64))).is_err());
    assert!(Endpoint::parse(&format!("ipp://printer/{}", "a".repeat(1023))).is_err());
    for byte in 0..=127 {
        let uri = format!("ipp://printer/path{}", char::from(byte));
        let _ = Endpoint::parse(&uri);
    }
}

#[test]
fn unknown_and_empty_capabilities_remain_distinct() {
    let mut capabilities = Capabilities::default();
    assert_eq!(capabilities.document_formats, None);
    capabilities.document_formats = Some(vec![]);
    assert_eq!(capabilities.document_formats, Some(vec![]));
    capabilities.sides = Some(vec!["future-side-mode".into()]);
    assert_eq!(capabilities.sides.unwrap(), ["future-side-mode"]);
    let unknown = JobStatus::Unknown(Some("future-state".into()));
    assert_ne!(unknown, JobStatus::Completed);
    assert_ne!(JobStatus::Pending, JobStatus::Completed);
    assert_eq!(PrintOptions::default().copies, None);
}

#[test]
fn identifiers_and_timeouts_validate_their_boundaries() {
    for id in ["", "  ", "id\nsecret", "id\0"] {
        assert_eq!(DeviceId::new(id), Err(Error::InvalidIdentifier));
    }
    assert!(DeviceId::new(&"x".repeat(1024)).is_err());
    assert_eq!(
        DeviceId::new("synthetic-device-1").unwrap().as_str(),
        "synthetic-device-1"
    );
    assert_eq!(Timeout::new(Duration::ZERO), Err(Error::InvalidTimeout));
    assert_eq!(timeout().duration(), Duration::from_secs(1));
    let job = JobIdentity {
        printer: endpoint(),
        id: NonZeroU32::new(1).unwrap(),
        uri: None,
    };
    assert_eq!(job.id.get(), 1);
    assert!(job.uri.is_none());
}

fn endpoint() -> Endpoint {
    Endpoint::parse("ipps://printer.example/ipp/print").unwrap()
}

fn timeout() -> Timeout {
    Timeout::new(Duration::from_secs(1)).unwrap()
}

struct FakeBackend {
    printers: Result<Vec<Printer>, Error>,
}

impl DiscoveryProvider for FakeBackend {
    fn discover(&self, _timeout: Timeout) -> Result<Vec<Printer>, Error> {
        self.printers.clone()
    }
}

impl PrinterBackend for FakeBackend {
    fn job_status(&self, _job: &JobIdentity, _timeout: Timeout) -> Result<Job, Error> {
        Err(Error::Unsupported)
    }

    fn cancel_job(&self, _job: &JobIdentity, _timeout: Timeout) -> Result<(), Error> {
        Err(Error::Unsupported)
    }

    fn print(
        &self,
        _endpoint: &Endpoint,
        _document: &Document,
        _options: &PrintOptions,
        _timeout: Timeout,
    ) -> Result<JobIdentity, Error> {
        Err(Error::Unsupported)
    }

    fn inspect(&self, endpoint: &Endpoint, _timeout: Timeout) -> Result<Printer, Error> {
        self.printers
            .clone()?
            .into_iter()
            .find(|printer| &printer.endpoint == endpoint)
            .ok_or(Error::Unavailable)
    }
}

#[test]
fn fake_backend_reads_capabilities_without_hardware() {
    let printer = Printer {
        id: DeviceId::new("synthetic-device-1").unwrap(),
        endpoint: endpoint(),
        name: None,
        make_and_model: None,
        status: PrinterStatus::Unknown(None),
        capabilities: Capabilities::default(),
    };
    let fake = FakeBackend {
        printers: Ok(vec![printer.clone()]),
    };
    let discovery: &dyn DiscoveryProvider = &fake;
    let backend: &dyn PrinterBackend = &fake;
    assert_eq!(
        discovery.discover(timeout()).unwrap().as_slice(),
        std::slice::from_ref(&printer)
    );
    assert_eq!(backend.inspect(&endpoint(), timeout()).unwrap(), printer);
    let job = JobIdentity {
        printer: endpoint(),
        id: NonZeroU32::new(1).unwrap(),
        uri: None,
    };
    assert_eq!(backend.job_status(&job, timeout()), Err(Error::Unsupported));
    assert_eq!(backend.cancel_job(&job, timeout()), Err(Error::Unsupported));
    assert_eq!(
        backend.inspect(&Endpoint::parse("ipp://other.example/").unwrap(), timeout()),
        Err(Error::Unavailable)
    );
    assert_eq!(
        backend.print(
            &endpoint(),
            &Document::new(include_bytes!("../../../tests/fixtures/one-page.pdf").to_vec())
                .unwrap(),
            &PrintOptions::default(),
            timeout()
        ),
        Err(Error::Unsupported)
    );
    let empty = FakeBackend {
        printers: Ok(vec![]),
    };
    assert!(empty.discover(timeout()).unwrap().is_empty());
}

#[test]
fn fake_backend_propagates_typed_errors() {
    for error in [
        Error::TimedOut,
        Error::AccessDenied,
        Error::Unsupported,
        Error::InvalidResponse,
        Error::Unavailable,
    ] {
        let fake = FakeBackend {
            printers: Err(error.clone()),
        };
        assert_eq!(fake.discover(timeout()), Err(error.clone()));
        assert_eq!(fake.inspect(&endpoint(), timeout()), Err(error.clone()));
        assert!(!error.to_string().is_empty());
    }
}
