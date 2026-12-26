#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/print_server.rs"]
mod support;
use fixtures::*;
use printer_core::*;
use printer_engine::IppBackend;
use std::{num::NonZeroU32, time::Duration};
use support::*;
const PDF: &[u8] = include_bytes!("../../../tests/fixtures/one-page.pdf");
fn timeout() -> Timeout {
    Timeout::new(Duration::from_secs(2)).unwrap()
}
fn preflight() -> Option<Vec<u8>> {
    Some(http("200 OK", "application/ipp", &complete_response()))
}
fn receipt(status: u16, id: Option<i32>, uri: Option<&str>) -> Vec<u8> {
    let mut bytes = response();
    bytes[2..4].copy_from_slice(&status.to_be_bytes());
    *bytes.last_mut().unwrap() = 2;
    if let Some(id) = id {
        attribute(&mut bytes, 0x21, "job-id", &id.to_be_bytes());
    }
    if let Some(uri) = uri {
        attribute(&mut bytes, 0x45, "job-uri", uri.as_bytes());
    }
    bytes.push(3);
    bytes
}
fn body(request: &[u8]) -> &[u8] {
    let offset = request.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    &request[offset..]
}
type Attribute = (u8, String, Vec<u8>);
fn attributes(bytes: &[u8]) -> (Vec<Attribute>, &[u8]) {
    let mut offset = 9;
    let mut attributes = Vec::new();
    loop {
        let tag = bytes[offset];
        offset += 1;
        if tag == 3 {
            return (attributes, &bytes[offset..]);
        }
        if tag < 16 {
            continue;
        }
        let n = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        offset += 2;
        let name = String::from_utf8(bytes[offset..offset + n].to_vec()).unwrap();
        offset += n;
        let n = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        offset += 2;
        attributes.push((tag, name, bytes[offset..offset + n].to_vec()));
        offset += n;
    }
}
#[test]
fn exactly_one_print_job_has_expected_options_and_unmodified_document() {
    let job_uri = "ipp://printer.example/jobs/27";
    let (uri, server) = server(vec![
        preflight(),
        Some(http(
            "200 OK",
            "application/ipp",
            &receipt(0, Some(27), Some(job_uri)),
        )),
    ]);
    let document = Document::new(PDF.to_vec()).unwrap();
    let options = PrintOptions {
        copies: NonZeroU32::new(2),
        media: Some("iso_a4_210x297mm".into()),
        sides: Some("two-sided-long-edge".into()),
        color_mode: Some("vendor-future-mode".into()),
    };
    let job = IppBackend
        .print(
            &Endpoint::parse(&uri).unwrap(),
            &document,
            &options,
            timeout(),
        )
        .unwrap();
    assert_eq!(job.id.get(), 27);
    assert_eq!(job.uri.unwrap().as_str(), job_uri);
    assert_eq!(job.printer.as_str(), uri);
    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(&body(&requests[0])[..8], &[1, 1, 0, 11, 0, 0, 0, 1]);
    let print = body(&requests[1]);
    assert_eq!(&print[..9], &[1, 1, 0, 2, 0, 0, 0, 1, 1]);
    let (attrs, document) = attributes(print);
    assert_eq!(document, PDF);
    for (tag, name, value) in [
        (0x45, "printer-uri", uri.as_bytes()),
        (0x49, "document-format", b"application/pdf"),
        (0x22, "ipp-attribute-fidelity", &[1]),
        (0x21, "copies", &[0, 0, 0, 2]),
        (0x44, "media", b"iso_a4_210x297mm"),
        (0x44, "sides", b"two-sided-long-edge"),
        (0x44, "print-color-mode", b"vendor-future-mode"),
    ] {
        assert!(
            attrs
                .iter()
                .any(|(t, n, v)| *t == tag && n == name && v == value),
            "{name}"
        );
    }
}
#[test]
fn unsupported_format_and_options_never_submit_document() {
    for options in [
        PrintOptions::default(),
        PrintOptions {
            copies: NonZeroU32::new(100),
            ..PrintOptions::default()
        },
        PrintOptions {
            color_mode: Some("color".into()),
            ..PrintOptions::default()
        },
    ] {
        let document = if options == PrintOptions::default() {
            Document::new(vec![255, 216, 255, 224, 0, 2, 255, 217]).unwrap()
        } else {
            Document::new(PDF.to_vec()).unwrap()
        };
        let (uri, server) = server(vec![preflight()]);
        assert!(matches!(
            IppBackend.print(
                &Endpoint::parse(&uri).unwrap(),
                &document,
                &options,
                timeout()
            ),
            Err(Error::UnsupportedFormat | Error::UnsupportedOption(_))
        ));
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert!(!body(&requests[0]).windows(PDF.len()).any(|w| w == PDF));
    }
}
#[test]
fn uncertain_replies_and_dropped_connections_are_never_retried() {
    for reply in [
        None,
        Some(http("500 Failure", "text/plain", b"private-body")),
        Some(http("200 OK", "application/ipp", b"truncated")),
        Some(http("200 OK", "application/ipp", &receipt(0, None, None))),
        Some(http(
            "200 OK",
            "application/ipp",
            &receipt(0, Some(0), None),
        )),
        Some(http(
            "200 OK",
            "application/ipp",
            &receipt(0, Some(1), Some("http://invalid/")),
        )),
        Some(http(
            "200 OK",
            "application/ipp",
            &receipt(1, Some(1), None),
        )),
    ] {
        let (uri, server) = server(vec![preflight(), reply]);
        assert_eq!(
            IppBackend.print(
                &Endpoint::parse(&uri).unwrap(),
                &Document::new(PDF.to_vec()).unwrap(),
                &PrintOptions::default(),
                timeout()
            ),
            Err(Error::SubmissionUncertain)
        );
        assert_eq!(server.join().unwrap().len(), 2);
    }
}
#[test]
fn explicit_ipp_rejection_is_reported_and_optional_job_uri_may_be_absent() {
    for code in [0u16, 0x040a, 0x040b, 0x0411, 0x0500] {
        let (uri, server) = server(vec![
            preflight(),
            Some(http(
                "200 OK",
                "application/ipp",
                &receipt(code, Some(8), None),
            )),
        ]);
        let result = IppBackend.print(
            &Endpoint::parse(&uri).unwrap(),
            &Document::new(PDF.to_vec()).unwrap(),
            &PrintOptions::default(),
            timeout(),
        );
        if code == 0 {
            assert_eq!(result.unwrap().uri, None);
        } else {
            assert_eq!(result, Err(Error::PrintRejected(code)));
        }
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 2);
        let (attrs, document) = attributes(body(&requests[1]));
        assert_eq!(document, PDF);
        assert!(!attrs.iter().any(|(_, name, _)| {
            ["copies", "media", "sides", "print-color-mode"].contains(&name.as_str())
        }));
    }
}

#[test]
fn jpeg_envelope_is_sent_only_when_its_media_type_is_advertised() {
    let jpeg = vec![255, 216, 255, 224, 0, 2, 255, 217];
    let mut capabilities = response();
    attribute(
        &mut capabilities,
        0x49,
        "document-format-supported",
        b"image/jpeg",
    );
    capabilities.push(3);
    let (uri, server) = server(vec![
        Some(http("200 OK", "application/ipp", &capabilities)),
        Some(http(
            "200 OK",
            "application/ipp",
            &receipt(0, Some(9), None),
        )),
    ]);
    let job = IppBackend
        .print(
            &Endpoint::parse(&uri).unwrap(),
            &Document::new(jpeg.clone()).unwrap(),
            &PrintOptions::default(),
            timeout(),
        )
        .unwrap();
    assert_eq!(job.id.get(), 9);
    let requests = server.join().unwrap();
    let (attrs, data) = attributes(body(&requests[1]));
    assert_eq!(data, jpeg);
    assert!(
        attrs
            .iter()
            .any(|(_, name, value)| name == "document-format" && value == b"image/jpeg")
    );
}
