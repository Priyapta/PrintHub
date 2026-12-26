#[path = "../../printer-engine/tests/support/fixtures.rs"]
mod fixtures;
#[path = "../../printer-engine/tests/support/print_server.rs"]
mod support;
use fixtures::*;
use std::{fs, process::Command};
use support::*;

#[test]
fn print_cli_reports_acceptance_and_uncertainty_without_claiming_completion() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/one-page.pdf"
    );
    for accepted in [true, false] {
        let mut reply = response();
        *reply.last_mut().unwrap() = 2;
        attribute(&mut reply, 0x21, "job-id", &17i32.to_be_bytes());
        reply.push(3);
        let (uri, server) = server(vec![
            Some(http("200 OK", "application/ipp", &complete_response())),
            if accepted {
                Some(http("200 OK", "application/ipp", &reply))
            } else {
                None
            },
        ]);
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args([
                "print",
                path,
                "--uri",
                &uri,
                "--copies",
                "2",
                "--sides",
                "two-sided-long-edge",
                "--timeout",
                "2",
            ])
            .output()
            .unwrap();
        assert_eq!(server.join().unwrap().len(), 2);
        if accepted {
            assert!(output.status.success(), "{:?}", output.stderr);
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains("job-id 17"));
            assert!(text.contains("bukan berarti selesai"));
            assert!(!text.contains("PrintHub simulator fixture"));
        } else {
            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            let text = String::from_utf8(output.stderr).unwrap();
            assert!(text.contains("tidak pasti"));
            assert!(text.contains("dua kali"));
            assert!(!text.contains("PrintHub simulator fixture"));
        }
    }
}
#[test]
fn rejects_missing_invalid_directory_socket_and_large_input_before_any_network() {
    let dir = std::env::temp_dir().join(format!(
        "printhub-print-input-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let invalid = dir.join("looks-like-pdf.pdf");
    fs::write(&invalid, b"private document not a PDF").unwrap();
    let large = dir.join("large.pdf");
    fs::File::create(&large)
        .unwrap()
        .set_len(printer_core::MAX_DOCUMENT_BYTES as u64 + 1)
        .unwrap();
    let socket = dir.join("socket");
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    for path in [dir.join("missing.pdf"), invalid, large, socket, dir.clone()] {
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args([
                "print",
                path.to_str().unwrap(),
                "--uri",
                "ipp://127.0.0.1:9/ipp/test",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let text = String::from_utf8(output.stderr).unwrap();
        assert!(!text.contains("private document"));
        assert!(!text.contains("printer tidak tersedia"));
    }
    fs::remove_dir_all(dir).unwrap();
}
