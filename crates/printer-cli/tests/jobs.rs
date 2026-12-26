#[path = "../../printer-engine/tests/support/fixtures.rs"]
mod fixtures;
#[path = "../../printer-engine/tests/support/print_server.rs"]
mod support;

use fixtures::*;
use std::process::Command;
use support::*;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_printhub"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn cli_can_inspect_and_cancel_an_accepted_job_without_false_completion() {
    let mut accepted = response();
    *accepted.last_mut().unwrap() = 2;
    attribute(&mut accepted, 0x21, "job-id", &17i32.to_be_bytes());
    attribute(
        &mut accepted,
        0x45,
        "job-uri",
        b"ipp://printer.example/jobs/17",
    );
    accepted.push(3);
    let mut processing = accepted.clone();
    processing.pop();
    attribute(&mut processing, 0x23, "job-state", &5i32.to_be_bytes());
    processing.push(3);
    let mut canceled = processing.clone();
    let last = canceled.len() - 2;
    canceled[last] = 7;
    let mut cancel = response();
    cancel.pop();
    cancel.push(3);
    let (uri, server) = server(vec![
        Some(http("200 OK", "application/ipp", &complete_response())),
        Some(http("200 OK", "application/ipp", &accepted)),
        Some(http("200 OK", "application/ipp", &processing)),
        Some(http("200 OK", "application/ipp", &cancel)),
        Some(http("200 OK", "application/ipp", &canceled)),
    ]);
    let print = run(&[
        "print",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/one-page.pdf"
        ),
        "--uri",
        &uri,
    ]);
    assert!(print.status.success(), "{:?}", print.stderr);
    for (action, expected) in [
        ("status", "processing"),
        ("cancel", "Permintaan pembatalan diterima"),
        ("status", "canceled"),
    ] {
        let output = run(&["job", action, "--id", "17", "--uri", &uri, "--timeout", "2"]);
        assert!(output.status.success(), "{:?}", output.stderr);
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("completed"));
        if action == "status" {
            assert!(text.contains("job-id: 17"));
            assert!(text.contains("ipp://printer.example/jobs/17"));
        } else {
            assert!(text.contains("belum tentu berhenti"));
        }
        assert!(!text.contains("PrintHub simulator fixture"));
    }
    assert_eq!(server.join().unwrap().len(), 5);
}

#[test]
fn job_cli_errors_do_not_leak_response_body() {
    for (action, response, expected) in [
        (
            "status",
            Some(http("401 Unauthorized", "text/plain", b"private secret")),
            "autentikasi",
        ),
        (
            "cancel",
            Some(http("403 Forbidden", "text/plain", b"private secret")),
            "akses ditolak",
        ),
        ("cancel", None, "pembatalan tidak pasti"),
    ] {
        let (uri, server) = server(vec![response]);
        let output = run(&["job", action, "--uri", &uri, "--id", "17"]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(text.contains(expected), "{text}");
        assert!(!text.contains("private secret"));
        assert_eq!(server.join().unwrap().len(), 1);
    }
}

#[test]
fn invalid_job_arguments_fail_before_network_and_help_is_available() {
    for action in ["status", "cancel"] {
        for id in ["0", "-1", "+1", "2147483648", "4294967296", "", "abc"] {
            let output = run(&[
                "job",
                action,
                "--uri",
                "ipp://127.0.0.1:9/ipp/test",
                "--id",
                id,
            ]);
            assert_eq!(output.status.code(), Some(2));
            assert!(output.stdout.is_empty());
        }
    }
    for args in [
        vec!["job"],
        vec!["job", "list"],
        vec!["job", "status"],
        vec!["job", "cancel", "--id", "1"],
        vec!["job", "status", "--uri", "http://printer/", "--id", "1"],
        vec![
            "job",
            "status",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--id",
            "2",
        ],
        vec![
            "job",
            "status",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--timeout",
            "0",
        ],
        vec![
            "job",
            "status",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--timeout",
            "61",
        ],
        vec![
            "job",
            "status",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--timeout",
            "+1",
        ],
        vec![
            "job",
            "status",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--timeout",
        ],
        vec![
            "job",
            "cancel",
            "--uri",
            "ipp://printer/",
            "--id",
            "1",
            "--unknown",
            "2",
        ],
    ] {
        assert_eq!(run(&args).status.code(), Some(2));
    }
    for args in [
        vec!["job", "--help"],
        vec!["job", "status", "--help"],
        vec!["job", "cancel", "--help"],
    ] {
        let output = run(&args);
        assert!(output.status.success());
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("job status")
        );
    }
}
