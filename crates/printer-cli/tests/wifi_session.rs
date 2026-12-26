#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn connection_session_survives_failures_and_restores_original() {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("printhub-session-{}-{unique}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let executable = root.join("nmcli");
    fs::write(&executable, include_str!("fixtures/nmcli-session")).unwrap();
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |connect: bool, mode: &str| {
        let args = if connect {
            vec!["wifi", "connect", "Printer Test", "--interface", "wlo1"]
        } else {
            vec!["wifi", "disconnect", "--interface", "wlo1"]
        };
        Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args(args)
            .env("PATH", &root)
            .env("XDG_STATE_HOME", root.join("state"))
            .env("PRINTHUB_FAKE_ACTIVE", root.join("active"))
            .env("PRINTHUB_FAKE_MODE", mode)
            .env("PRINTHUB_FAKE_CALLS", root.join("calls"))
            .output()
            .unwrap()
    };
    let session = root.join("state/printhub/wlo1.session");
    let missing = run(false, "ok");
    assert!(
        missing.status.success(),
        "{}",
        String::from_utf8_lossy(&missing.stderr)
    );
    assert!(String::from_utf8_lossy(&missing.stdout).contains("Tidak ada sesi Wi-Fi PrintHub"));
    assert!(!root.join("calls").exists());
    assert!(run(true, "ok").status.success());
    let saved = fs::read_to_string(&session).unwrap();
    assert_eq!(saved, "11111111-1111-1111-1111-111111111111");
    fs::rename(&executable, root.join("nmcli.saved")).unwrap();
    assert!(!run(false, "ok").status.success());
    assert_eq!(fs::read_to_string(&session).unwrap(), saved);
    fs::rename(root.join("nmcli.saved"), &executable).unwrap();
    assert!(!run(true, "ok").status.success());
    assert_eq!(fs::read_to_string(&session).unwrap(), saved);
    assert!(!run(false, "restore-fail").status.success());
    assert!(session.exists());
    assert!(run(false, "ok").status.success());
    assert!(!session.exists());
    let calls = fs::read(root.join("calls")).unwrap();
    let repeated = run(false, "ok");
    assert!(repeated.status.success());
    assert!(String::from_utf8_lossy(&repeated.stdout).contains("koneksi tidak diubah"));
    assert_eq!(fs::read(root.join("calls")).unwrap(), calls);
    assert_eq!(
        fs::read_to_string(root.join("active")).unwrap().trim(),
        saved
    );
    assert!(!run(true, "connect-fail").status.success());
    assert!(!session.exists());
    assert!(!run(true, "fail-both").status.success());
    assert!(session.exists());
    assert!(run(false, "ok").status.success());
    fs::write(&session, "invalid session").unwrap();
    assert!(!run(false, "ok").status.success());
    assert!(session.exists());
    fs::remove_dir_all(root).unwrap();
}
