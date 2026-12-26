use std::{collections::BTreeMap, io::Read, net::SocketAddr, num::NonZeroU32, time::Instant};

use printer_core::{
    Capabilities, DeviceId, Document, Endpoint, Error, Job, JobIdentity, JobStatus, PrintOptions,
    Printer, PrinterBackend, PrinterStatus, Timeout,
};
use ureq::{
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};

mod codec;
mod resolve;

const MAX_RESPONSE: u64 = 1024 * 1024;

/// Adapter sinkron untuk atribut printer dan pengiriman satu Print-Job.
pub struct IppBackend;

impl PrinterBackend for IppBackend {
    fn job_status(&self, job: &JobIdentity, timeout: Timeout) -> Result<Job, Error> {
        let request = codec::job_request(job, false)?;
        let deadline = Instant::now()
            .checked_add(timeout.duration())
            .ok_or(Error::InvalidTimeout)?;
        let bytes = exchange(&job.printer, &request, &[], deadline)?;
        codec::job_response(job, &bytes)
    }

    fn cancel_job(&self, job: &JobIdentity, timeout: Timeout) -> Result<(), Error> {
        let request = codec::job_request(job, true)?;
        let deadline = Instant::now()
            .checked_add(timeout.duration())
            .ok_or(Error::InvalidTimeout)?;
        let bytes =
            exchange(&job.printer, &request, &[], deadline).map_err(|error| match error {
                Error::AuthenticationRequired | Error::AccessDenied => error,
                _ => Error::CancellationUncertain,
            })?;
        codec::cancel_response(&bytes).map_err(|error| match error {
            Error::InvalidResponse => Error::CancellationUncertain,
            _ => error,
        })
    }

    fn inspect(&self, endpoint: &Endpoint, timeout: Timeout) -> Result<Printer, Error> {
        let deadline = Instant::now()
            .checked_add(timeout.duration())
            .ok_or(Error::InvalidTimeout)?;
        let bytes = exchange(endpoint, &codec::request(endpoint), &[], deadline)?;
        codec::response(endpoint, &bytes)
    }

    fn print(
        &self,
        endpoint: &Endpoint,
        document: &Document,
        options: &PrintOptions,
        timeout: Timeout,
    ) -> Result<JobIdentity, Error> {
        options.validate_syntax()?;
        let deadline = Instant::now()
            .checked_add(timeout.duration())
            .ok_or(Error::InvalidTimeout)?;
        let printer = self.inspect(endpoint, timeout)?;
        options.validate(&printer.capabilities, document)?;
        if Instant::now() >= deadline {
            return Err(Error::TimedOut);
        }
        let request = codec::print_request(endpoint, document, options);
        // Setelah masuk transport, kegagalan diperlakukan ambigu; tidak ada retry.
        let bytes = exchange(endpoint, &request, document.bytes(), deadline)
            .map_err(|_| Error::SubmissionUncertain)?;
        match codec::print_response(endpoint, &bytes) {
            Ok(job) => Ok(job),
            Err(Error::PrintRejected(status)) => Err(Error::PrintRejected(status)),
            Err(_) => Err(Error::SubmissionUncertain),
        }
    }
}

fn exchange(
    endpoint: &Endpoint,
    request: &[u8],
    document: &[u8],
    deadline: Instant,
) -> Result<Vec<u8>, Error> {
    let uri = transport_uri(endpoint)?;
    let host = uri.host().ok_or(Error::InvalidEndpoint)?;
    let addresses = if host
        .trim_end_matches('.')
        .to_ascii_lowercase()
        .ends_with(".local")
    {
        Some(resolve::local(
            host,
            uri.port_u16().unwrap_or(631),
            deadline,
        )?)
    } else {
        None
    };
    let remaining = deadline
        .checked_duration_since(Instant::now())
        .filter(|v| !v.is_zero())
        .ok_or(Error::TimedOut)?;
    let config = Config::builder()
        .proxy(None)
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(remaining))
        .timeout_resolve(Some(remaining))
        .max_response_header_size(16 * 1024)
        .build();
    let agent = ureq::Agent::with_parts(
        config,
        DefaultConnector::default(),
        PrinterResolver(addresses),
    );
    let mut reader = request.chain(document);
    let mut response = agent
        .post(uri.to_string())
        .header("Content-Type", "application/ipp")
        .header("Accept", "application/ipp")
        .header("Accept-Encoding", "identity")
        .header(
            "Content-Length",
            (request.len() + document.len()).to_string(),
        )
        .send(ureq::SendBody::from_reader(&mut reader))
        .map_err(transport_error)?;
    match response.status().as_u16() {
        200 => {}
        401 => return Err(Error::AuthenticationRequired),
        403 => return Err(Error::AccessDenied),
        _ => return Err(Error::InvalidResponse),
    }
    let headers = response.headers();
    if headers.get_all("content-type").iter().count() != 1
        || !headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("application/ipp"))
        || headers.contains_key("content-encoding")
    {
        return Err(Error::InvalidResponse);
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE)
        .read_to_vec()
        .map_err(transport_error)?;
    if Instant::now() >= deadline {
        return Err(Error::TimedOut);
    }
    Ok(bytes)
}

fn transport_uri(endpoint: &Endpoint) -> Result<Uri, Error> {
    let (_, rest) = endpoint
        .as_str()
        .split_once("://")
        .ok_or(Error::InvalidEndpoint)?;
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let explicit_port = if authority.starts_with('[') {
        authority.contains("]:")
    } else {
        authority.contains(':')
    };
    let port = if explicit_port { "" } else { ":631" };
    format!(
        "{}://{authority}{port}/{path}",
        if endpoint.is_secure() {
            "https"
        } else {
            "http"
        }
    )
    .parse()
    .map_err(|_| Error::InvalidEndpoint)
}

fn transport_error(error: ureq::Error) -> Error {
    match error {
        ureq::Error::Timeout(_) => Error::TimedOut,
        ureq::Error::Io(ref e) if e.kind() == std::io::ErrorKind::TimedOut => Error::TimedOut,
        ureq::Error::Rustls(_) | ureq::Error::Tls(_) | ureq::Error::TlsRequired => {
            Error::AccessDenied
        }
        ureq::Error::BodyExceedsLimit(_)
        | ureq::Error::LargeResponseHeader(_, _)
        | ureq::Error::Protocol(_) => Error::InvalidResponse,
        _ => Error::Unavailable,
    }
}

#[derive(Debug)]
struct PrinterResolver(Option<Vec<SocketAddr>>);

impl Resolver for PrinterResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        if let Some(addresses) = &self.0 {
            let mut result = self.empty();
            for address in addresses.iter().take(16) {
                result.push(*address);
            }
            if result.is_empty() {
                return Err(ureq::Error::HostNotFound);
            }
            Ok(result)
        } else {
            DefaultResolver::default().resolve(uri, config, timeout)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transport_keeps_host_path_and_secure_scheme_with_ipp_default_port() {
        for (input, expected) in [
            (
                "ipp://printer.example/ipp/print",
                "http://printer.example:631/ipp/print",
            ),
            (
                "IPPS://printer.local/a%20b",
                "https://printer.local:631/a%20b",
            ),
            ("ipps://[::1]:7443/", "https://[::1]:7443/"),
        ] {
            assert_eq!(
                transport_uri(&Endpoint::parse(input).unwrap())
                    .unwrap()
                    .to_string(),
                expected
            );
        }
    }
}
