#[path = "../../printer-engine/tests/support/mod.rs"]
mod support;
use std::{process::Command, time::Duration};

#[test]
fn info_and_capabilities_read_and_escape_simulator_values() {
    for command in ["info", "capabilities"] {
        let (uri, server) = support::server(
            "200 OK",
            "application/ipp",
            support::complete_response(),
            Duration::ZERO,
        );
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args([command, "--uri", &uri, "--timeout", "2"])
            .output()
            .unwrap();
        server.join().unwrap();
        assert!(output.status.success(), "{:?}", output.stderr);
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(!text.contains('\x1b'));
        if command == "info" {
            assert!(text.contains("Simulator\\u{1b}[31m"));
            assert!(text.contains("processing"));
        } else {
            assert!(text.contains("application/pdf"));
            assert!(text.contains("vendor-future-mode"));
            assert!(text.contains("copies: 1–12"));
            assert!(text.contains("color-supported: true"));
        }
        assert!(text.contains("tidak ada pekerjaan cetak"));
    }
}

#[test]
fn inspection_errors_exit_without_disclosing_response_body() {
    let (uri, server) = support::server(
        "403 Forbidden",
        "text/plain",
        b"secret-response-body".to_vec(),
        Duration::ZERO,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
        .args(["info", "--uri", &uri])
        .output()
        .unwrap();
    server.join().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("akses ditolak"));
    assert!(!stderr.contains("secret-response-body"));
}
