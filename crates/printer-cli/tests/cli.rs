use std::process::Command;

#[test]
fn help_and_invalid_arguments() {
    for args in [
        vec![],
        vec!["--help"],
        vec!["-h"],
        vec!["discover", "--help"],
        vec!["wifi", "--help"],
        vec!["info", "--help"],
        vec!["capabilities", "--help"],
        vec!["print", "--help"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("PrintHub"));
        assert!(stdout.contains("Penggunaan:"));
        assert!(stdout.contains("belum tersedia"));
    }

    for args in [
        vec!["print"],
        vec!["print", "file.pdf"],
        vec!["print", "file.pdf", "--uri", "http://printer/"],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--copies",
            "0",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--copies",
            "+1",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--copies",
            "2147483648",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--media",
            "bad\nvalue",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--timeout",
            "0",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--timeout",
            "61",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--timeout",
            "+1",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--unknown",
            "1",
        ],
        vec![
            "print",
            "file.pdf",
            "--uri",
            "ipp://127.0.0.1/",
            "--uri",
            "ipp://127.0.0.1/",
        ],
        vec!["print", "file.pdf", "--uri", "ipp://127.0.0.1/", "--copies"],
        vec!["info"],
        vec!["capabilities", "--uri", "http://printer/"],
        vec!["info", "--uri", "ipps://user:secret@printer/"],
        vec!["info", "--uri", "ipp://printer/", "--timeout", "0"],
        vec!["info", "--uri", "ipp://printer/", "--timeout", "61"],
        vec!["info", "--uri", "ipp://printer/", "--timeout", "+1"],
        vec!["--help", "print"],
        vec!["--version"],
        vec!["wifi"],
        vec!["wifi", "connect"],
        vec!["wifi", "list", "extra"],
        vec!["discover", "--timeout"],
        vec!["discover", "--timeout", "0"],
        vec!["discover", "--timeout", "61"],
        vec!["discover", "--timeout", "-1"],
        vec!["discover", "--timeout", "nan"],
        vec!["discover", "--timeout", "+1"],
        vec!["discover", "--uri", "http://printer/"],
        vec!["discover", "--uri", "ipp://user:secret@printer/"],
        vec!["discover", "--uri", "ipp://printer/", "--timeout", "1"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(!output.stderr.is_empty());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn manual_uri_is_validation_only() {
    for uri in [
        "ipp://printer.example/ipp/print",
        "ipps://[2001:db8::5]:631/ipp/print",
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_printhub"))
            .args(["discover", "--uri", uri])
            .output()
            .unwrap();
        assert!(output.status.success());
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains(uri));
        assert!(text.contains("Koneksi belum diverifikasi"));
        assert!(text.contains("tidak ada akses jaringan"));
    }
}
