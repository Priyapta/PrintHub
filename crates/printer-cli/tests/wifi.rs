#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn wifi_list_handles_system_tool_results_without_using_hardware() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory =
        std::env::temp_dir().join(format!("printhub-wifi-{}-{unique}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let tool = directory.join("nmcli");
    fs::write(&tool, include_str!("fixtures/nmcli")).unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |mode: &str| {
        Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args(["wifi", "list"])
            .env("PATH", &directory)
            .env("PRINTHUB_TEST_WIFI", mode)
            .output()
            .unwrap()
    };

    let output = run("success");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("Rumah Sintetis"));
    assert!(text.contains("DIRECT-Test-Printer"));
    assert!(text.contains("koneksi tidak diubah"));
    assert!(!text.contains('\x1b'));
    assert!(text.contains("\\u{1b}"));

    let output = run("empty");
    assert!(output.status.success());
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("Tidak ada jaringan Wi-Fi")
    );

    for mode in ["failure", "invalid"] {
        let output = run(mode);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
    fs::remove_file(&tool).unwrap();
    let output = run("success");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("nmcli tidak ditemukan")
    );
    fs::remove_dir(&directory).unwrap();
}
