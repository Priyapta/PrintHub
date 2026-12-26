use std::{io, process::Command};

/// Menampilkan access point lewat NetworkManager tanpa mengaktifkan koneksi.
pub fn list_wifi() -> io::Result<String> {
    let output = Command::new("nmcli")
        .args([
            "--colors",
            "no",
            "--wait",
            "10",
            "--mode",
            "tabular",
            "--fields",
            "IN-USE,SSID,SIGNAL,SECURITY",
            "device",
            "wifi",
            "list",
            "--rescan",
            "auto",
        ])
        .env("LC_ALL", "C")
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "nmcli gagal ({}); periksa NetworkManager, radio Wi-Fi, dan izin pemindaian",
            output.status
        )));
    }
    if output.stdout.len() > 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "daftar Wi-Fi terlalu besar",
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "keluaran nmcli bukan UTF-8 yang valid",
        )
    })
}
