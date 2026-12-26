#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/print_server.rs"]
mod support;

use fixtures::*;
use printer_core::*;
use printer_engine::IppBackend;
use std::{num::NonZeroU32, time::Duration};
use support::*;

fn timeout() -> Timeout {
    Timeout::new(Duration::from_secs(2)).unwrap()
}

fn job(uri: &str) -> JobIdentity {
    JobIdentity {
        printer: Endpoint::parse(uri).unwrap(),
        id: NonZeroU32::new(27).unwrap(),
        uri: None,
    }
}

fn reply(code: u16, id: Option<i32>, state: Option<i32>) -> Vec<u8> {
    let mut bytes = response();
    bytes[2..4].copy_from_slice(&code.to_be_bytes());
    bytes.pop();
    if id.is_some() || state.is_some() {
        bytes.push(2);
    }
    if let Some(id) = id {
        attribute(&mut bytes, 0x21, "job-id", &id.to_be_bytes());
    }
    if let Some(state) = state {
        attribute(&mut bytes, 0x23, "job-state", &state.to_be_bytes());
    }
    bytes.push(3);
    bytes
}

fn body(request: &[u8]) -> &[u8] {
    let offset = request.windows(4).position(|v| v == b"\r\n\r\n").unwrap() + 4;
    &request[offset..]
}

#[test]
fn accepted_job_transitions_are_read_without_printing_again() {
    let mut replies = vec![
        Some(http("200 OK", "application/ipp", &complete_response())),
        Some(http("200 OK", "application/ipp", &reply(0, Some(27), None))),
    ];
    for state in [3, 5, 9] {
        let mut bytes = reply(0, Some(27), Some(state));
        bytes.pop();
        attribute(
            &mut bytes,
            0x45,
            "job-uri",
            b"ipp://printer.example/jobs/27",
        );
        bytes.push(3);
        replies.push(Some(http("200 OK", "application/ipp", &bytes)));
    }
    let (uri, server) = server(replies);
    let document =
        Document::new(include_bytes!("../../../tests/fixtures/one-page.pdf").to_vec()).unwrap();
    let accepted = IppBackend
        .print(
            &Endpoint::parse(&uri).unwrap(),
            &document,
            &PrintOptions::default(),
            timeout(),
        )
        .unwrap();
    for expected in [
        JobStatus::Pending,
        JobStatus::Processing,
        JobStatus::Completed,
    ] {
        let current = IppBackend.job_status(&accepted, timeout()).unwrap();
        assert_eq!(current.status, expected);
        assert_eq!(current.identity.id, accepted.id);
        assert_eq!(current.identity.printer, accepted.printer);
        assert_eq!(
            current.identity.uri.unwrap().as_str(),
            "ipp://printer.example/jobs/27"
        );
    }
    let requests = server.join().unwrap();
    assert_eq!(requests.len(), 5);
    for request in &requests[2..] {
        let bytes = body(request);
        assert_eq!(&bytes[..9], &[1, 1, 0, 9, 0, 0, 0, 1, 1]);
        let mut target = vec![];
        attribute(&mut target, 0x45, "printer-uri", uri.as_bytes());
        attribute(&mut target, 0x21, "job-id", &27i32.to_be_bytes());
        assert!(bytes.windows(target.len()).any(|w| w == target));
        assert!(bytes.windows(20).any(|w| w == b"requested-attributes"));
        assert_eq!(*bytes.last().unwrap(), 3);
        assert!(!bytes.windows(5).any(|w| w == b"%PDF-"));
    }
}

#[test]
fn remaining_states_and_unknown_attributes_stay_distinct() {
    let cases = [
        (Some(4), JobStatus::Held),
        (Some(6), JobStatus::Stopped),
        (Some(7), JobStatus::Canceled),
        (Some(8), JobStatus::Aborted),
        (Some(99), JobStatus::Unknown(Some("99".into()))),
        (None, JobStatus::Unknown(None)),
    ];
    let replies = cases
        .iter()
        .map(|(state, _)| {
            let mut bytes = reply(0, Some(27), *state);
            if state.is_none() {
                bytes.pop();
                attribute(&mut bytes, 0x12, "job-state", b"");
                bytes.push(3);
            }
            Some(http("200 OK", "application/ipp", &bytes))
        })
        .collect();
    let (uri, server) = server(replies);
    for (_, expected) in cases {
        assert_eq!(
            IppBackend.job_status(&job(&uri), timeout()).unwrap().status,
            expected
        );
    }
    assert_eq!(server.join().unwrap().len(), 6);
}

#[test]
fn cancellation_acceptance_is_followed_by_status_not_assumed_terminal() {
    let (uri, server) = server(vec![
        Some(http("200 OK", "application/ipp", &reply(0, None, None))),
        Some(http(
            "200 OK",
            "application/ipp",
            &reply(0, Some(27), Some(5)),
        )),
        Some(http(
            "200 OK",
            "application/ipp",
            &reply(0, Some(27), Some(7)),
        )),
    ]);
    let mut job = job(&uri);
    job.uri = Some(Endpoint::parse("ipps://unrelated.example/jobs/27").unwrap());
    assert_eq!(IppBackend.cancel_job(&job, timeout()), Ok(()));
    assert_eq!(
        IppBackend.job_status(&job, timeout()).unwrap().status,
        JobStatus::Processing
    );
    assert_eq!(
        IppBackend.job_status(&job, timeout()).unwrap().status,
        JobStatus::Canceled
    );
    let requests = server.join().unwrap();
    let bytes = body(&requests[0]);
    assert_eq!(&bytes[..9], &[1, 1, 0, 8, 0, 0, 0, 1, 1]);
    let mut target = vec![];
    attribute(&mut target, 0x45, "printer-uri", uri.as_bytes());
    attribute(&mut target, 0x21, "job-id", &27i32.to_be_bytes());
    assert_eq!(
        &bytes[bytes.len() - target.len() - 1..bytes.len() - 1],
        target
    );
}

#[test]
fn job_errors_preserve_refusal_authentication_and_missing_history() {
    for (code, expected) in [
        (0x0401, Error::AccessDenied),
        (0x0402, Error::AuthenticationRequired),
        (0x0403, Error::AccessDenied),
        (0x0404, Error::JobRejected(0x0404)),
        (0x0406, Error::JobNotFound),
        (0x0407, Error::JobNotFound),
        (0x0501, Error::Unsupported),
        (0x0500, Error::JobRejected(0x0500)),
    ] {
        let bytes = reply(code, None, None);
        let (uri, server) = server(vec![Some(http("200 OK", "application/ipp", &bytes)); 2]);
        assert_eq!(
            IppBackend.job_status(&job(&uri), timeout()),
            Err(expected.clone())
        );
        assert_eq!(IppBackend.cancel_job(&job(&uri), timeout()), Err(expected));
        assert_eq!(server.join().unwrap().len(), 2);
    }
    for (status, expected) in [
        ("401 Unauthorized", Error::AuthenticationRequired),
        ("403 Forbidden", Error::AccessDenied),
    ] {
        let (uri, server) = server(vec![
            Some(http(
                status,
                "application/ipp",
                b"private server detail"
            ));
            2
        ]);
        assert_eq!(
            IppBackend.job_status(&job(&uri), timeout()),
            Err(expected.clone())
        );
        assert_eq!(IppBackend.cancel_job(&job(&uri), timeout()), Err(expected));
        server.join().unwrap();
    }
}

#[test]
fn invalid_replies_and_lost_cancellation_response_never_trigger_retry() {
    let valid = reply(0, Some(27), Some(5));
    let mut wrong_type = reply(0, Some(27), None);
    wrong_type.pop();
    attribute(&mut wrong_type, 0x44, "job-state", b"completed");
    wrong_type.push(3);
    let mut invalid_uri = valid.clone();
    invalid_uri.pop();
    attribute(
        &mut invalid_uri,
        0x45,
        "job-uri",
        b"http://printer.example/jobs/27",
    );
    invalid_uri.push(3);
    for bytes in [
        reply(0, None, Some(9)),
        reply(0, Some(28), Some(9)),
        reply(0, Some(0), Some(9)),
        reply(0, Some(27), Some(0)),
        wrong_type,
        invalid_uri,
        valid[..valid.len() - 1].to_vec(),
    ] {
        let (uri, server) = server(vec![Some(http("200 OK", "application/ipp", &bytes))]);
        assert_eq!(
            IppBackend.job_status(&job(&uri), timeout()),
            Err(Error::InvalidResponse)
        );
        assert_eq!(server.join().unwrap().len(), 1);
    }
    for response in [
        None,
        Some(http("200 OK", "application/ipp", b"broken")),
        Some(http("500 Failure", "text/plain", b"private")),
    ] {
        let (uri, server) = server(vec![response]);
        assert_eq!(
            IppBackend.cancel_job(&job(&uri), timeout()),
            Err(Error::CancellationUncertain)
        );
        assert_eq!(server.join().unwrap().len(), 1);
    }
}

#[test]
fn out_of_range_job_id_is_rejected_before_network() {
    let mut job = job("ipp://127.0.0.1:9/ipp/test");
    job.id = NonZeroU32::new(i32::MAX as u32 + 1).unwrap();
    assert_eq!(
        IppBackend.job_status(&job, timeout()),
        Err(Error::InvalidIdentifier)
    );
    assert_eq!(
        IppBackend.cancel_job(&job, timeout()),
        Err(Error::InvalidIdentifier)
    );
}
