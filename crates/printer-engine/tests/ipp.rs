mod support;
use printer_core::{Endpoint, Error, PrinterBackend, PrinterStatus, Timeout};
use printer_engine::IppBackend;
use std::time::Duration;
use support::*;

fn timeout() -> Timeout {
    Timeout::new(Duration::from_secs(2)).unwrap()
}

#[test]
fn simulator_receives_read_only_request_and_normalizes_attributes() {
    let (uri, server) = server(
        "200 OK",
        "application/ipp",
        complete_response(),
        Duration::ZERO,
    );
    let printer = IppBackend
        .inspect(&Endpoint::parse(&uri).unwrap(), timeout())
        .unwrap();
    let request = server.join().unwrap();
    let header_end = request.windows(4).position(|v| v == b"\r\n\r\n").unwrap() + 4;
    let headers = String::from_utf8_lossy(&request[..header_end]);
    assert!(headers.starts_with("POST /ipp/test HTTP/1.1\r\n"));
    assert!(
        headers
            .to_ascii_lowercase()
            .contains("content-type: application/ipp")
    );
    let body = &request[header_end..];
    assert_eq!(&body[..9], &[1, 1, 0, 11, 0, 0, 0, 1, 1]);
    assert_eq!(*body.last().unwrap(), 3);
    assert!(body.windows(uri.len()).any(|w| w == uri.as_bytes()));
    for name in [
        "attributes-charset",
        "attributes-natural-language",
        "requested-attributes",
        "document-format-supported",
        "print-color-mode-supported",
    ] {
        assert!(body.windows(name.len()).any(|v| v == name.as_bytes()));
    }
    assert_eq!(printer.name.as_deref(), Some("Simulator\x1b[31m"));
    assert_eq!(
        printer.make_and_model.as_deref(),
        Some("PrintHub synthetic device")
    );
    assert_eq!(printer.status, PrinterStatus::Processing);
    let caps = printer.capabilities;
    assert_eq!(
        caps.document_formats.unwrap(),
        ["application/pdf", "image/pwg-raster"]
    );
    assert_eq!(caps.media.unwrap(), ["iso_a4_210x297mm"]);
    assert_eq!(caps.sides.unwrap(), ["one-sided", "two-sided-long-edge"]);
    let copies = caps.copies.unwrap();
    assert_eq!(copies.start().get(), 1);
    assert_eq!(copies.end().get(), 12);
    assert_eq!(caps.color_modes.unwrap(), ["vendor-future-mode"]);
    assert_eq!(caps.color_supported, Some(true));
}

#[test]
fn absent_out_of_band_and_unknown_values_are_preserved() {
    let mut reply = response();
    attribute(&mut reply, 0x12, "media-supported", b"");
    attribute(&mut reply, 0x23, "printer-state", &99i32.to_be_bytes());
    attribute(&mut reply, 0x22, "color-supported", &[0]);
    attribute(&mut reply, 0x44, "future-attribute", b"future-value");
    reply.push(3);
    let (uri, server) = server("200 OK", "application/ipp", reply, Duration::ZERO);
    let printer = IppBackend
        .inspect(&Endpoint::parse(&uri).unwrap(), timeout())
        .unwrap();
    server.join().unwrap();
    assert_eq!(printer.status, PrinterStatus::Unknown(Some("99".into())));
    assert_eq!(printer.name, None);
    assert_eq!(printer.capabilities.media, None);
    assert_eq!(printer.capabilities.document_formats, None);
    assert_eq!(printer.capabilities.color_supported, Some(false));
    assert_eq!(printer.capabilities.color_modes, None);
}

#[test]
fn rejects_http_errors_redirect_wrong_media_and_large_response() {
    for (status, mime, body, expected) in [
        (
            "401 Unauthorized",
            "application/ipp",
            vec![],
            Error::AuthenticationRequired,
        ),
        (
            "403 Forbidden",
            "application/ipp",
            vec![],
            Error::AccessDenied,
        ),
        (
            "302 Found\r\nLocation: http://127.0.0.1:1/",
            "application/ipp",
            vec![],
            Error::InvalidResponse,
        ),
        (
            "500 Failure",
            "application/ipp",
            vec![],
            Error::InvalidResponse,
        ),
        (
            "200 OK",
            "text/html",
            complete_response(),
            Error::InvalidResponse,
        ),
        (
            "200 OK",
            "application/ipp\r\nContent-Encoding: gzip",
            complete_response(),
            Error::InvalidResponse,
        ),
        (
            "200 OK",
            "application/ipp",
            vec![0; 1024 * 1024 + 1],
            Error::InvalidResponse,
        ),
    ] {
        let (uri, server) = server(status, mime, body, Duration::ZERO);
        assert_eq!(
            IppBackend.inspect(&Endpoint::parse(&uri).unwrap(), timeout()),
            Err(expected)
        );
        server.join().unwrap();
    }
}

#[test]
fn timeout_is_bounded_while_waiting_for_response() {
    let (uri, server) = server(
        "200 OK",
        "application/ipp",
        complete_response(),
        Duration::from_millis(300),
    );
    let start = std::time::Instant::now();
    assert_eq!(
        IppBackend.inspect(
            &Endpoint::parse(&uri).unwrap(),
            Timeout::new(Duration::from_millis(80)).unwrap()
        ),
        Err(Error::TimedOut)
    );
    assert!(start.elapsed() < Duration::from_secs(1));
    server.join().unwrap();
}

#[test]
fn job_deadlines_bound_status_and_preserve_uncertain_cancellation() {
    use printer_core::JobIdentity;
    use std::num::NonZeroU32;
    for cancel in [false, true] {
        let (uri, server) = server(
            "200 OK",
            "application/ipp",
            complete_response(),
            Duration::from_millis(300),
        );
        let job = JobIdentity {
            printer: Endpoint::parse(&uri).unwrap(),
            id: NonZeroU32::new(1).unwrap(),
            uri: None,
        };
        let start = std::time::Instant::now();
        let timeout = Timeout::new(Duration::from_millis(80)).unwrap();
        if cancel {
            assert_eq!(
                IppBackend.cancel_job(&job, timeout),
                Err(Error::CancellationUncertain)
            );
        } else {
            assert_eq!(IppBackend.job_status(&job, timeout), Err(Error::TimedOut));
        }
        assert!(start.elapsed() < Duration::from_secs(1));
        server.join().unwrap();
    }
}

#[test]
fn ipps_tls_failure_does_not_send_ipp_or_downgrade() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut header = [0; 5];
        stream.read_exact(&mut header).unwrap();
        assert_eq!(header[0], 22);
        let mut hello = vec![0; u16::from_be_bytes([header[3], header[4]]) as usize];
        stream.read_exact(&mut hello).unwrap();
        // TLS fatal unknown_ca alert, independently constructed from TLS record fields.
        stream.write_all(&[21, 3, 3, 0, 2, 2, 48]).unwrap();
        listener
    });
    let result = IppBackend.inspect(
        &Endpoint::parse(&format!("ipps://{address}/ipp/test")).unwrap(),
        timeout(),
    );
    // Penolakan TLS oleh peer adalah koneksi unavailable, bukan penolakan autentikasi IPP.
    assert_eq!(result, Err(Error::Unavailable));
    let listener = server.join().unwrap();
    listener.set_nonblocking(true).unwrap();
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn deadline_also_covers_reading_body_after_headers() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut request = Vec::new();
        let mut byte = [0];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        let request = String::from_utf8(request).unwrap();
        let length = request
            .lines()
            .find_map(|v| {
                v.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(str::trim)
                    .map(str::to_owned)
            })
            .unwrap()
            .parse()
            .unwrap();
        let mut body = vec![0; length];
        stream.read_exact(&mut body).unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/ipp\r\nContent-Length: 100\r\n\r\n\x01").unwrap();
        std::thread::sleep(Duration::from_millis(300));
    });
    let start = std::time::Instant::now();
    assert_eq!(
        IppBackend.inspect(
            &Endpoint::parse(&format!("ipp://{address}/ipp/test")).unwrap(),
            Timeout::new(Duration::from_millis(80)).unwrap()
        ),
        Err(Error::TimedOut)
    );
    assert!(start.elapsed() < Duration::from_secs(1));
    server.join().unwrap();
}
