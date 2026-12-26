use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::PathBuf,
    process::Command,
};

fn session(interface: &str) -> io::Result<(PathBuf, File)> {
    if interface.is_empty()
        || interface.len() > 32
        || !interface
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(io::Error::other("nama interface tidak valid"));
    }
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/state")))
        .ok_or_else(|| io::Error::other("direktori state pengguna tidak tersedia"))?;
    let directory = base.join("printhub");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&directory)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(directory.join(format!("{interface}.lock")))?;
    lock.try_lock()
        .map_err(|_| io::Error::other("operasi Wi-Fi lain masih berjalan"))?;
    Ok((directory.join(format!("{interface}.session")), lock))
}

fn uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
}

fn active(interface: &str) -> io::Result<String> {
    let output = Command::new("nmcli")
        .args([
            "--wait",
            "10",
            "-g",
            "GENERAL.CON-UUID",
            "device",
            "show",
            interface,
        ])
        .env("LC_ALL", "C")
        .output()?;
    let value = String::from_utf8(output.stdout)
        .map_err(|_| io::Error::other("respons NetworkManager tidak valid"))?;
    let value = value.trim();
    if !output.status.success() || !uuid(value) {
        return Err(io::Error::other(
            "interface harus memiliki koneksi aktif yang tersimpan",
        ));
    }
    Ok(value.to_owned())
}

fn restore(interface: &str, original: &str) -> io::Result<()> {
    let status = Command::new("nmcli")
        .args([
            "--wait",
            "30",
            "connection",
            "up",
            "uuid",
            original,
            "ifname",
            interface,
        ])
        .status()?;
    if !status.success() || active(interface)? != original {
        return Err(io::Error::other(
            "pemulihan Wi-Fi belum berhasil; catatan sesi disimpan, ulangi wifi disconnect",
        ));
    }
    Ok(())
}

pub fn connect_wifi(interface: &str, ssid: &str) -> io::Result<()> {
    if ssid.is_empty()
        || ssid.len() > 32
        || ssid.starts_with('-')
        || ssid.chars().any(char::is_control)
    {
        return Err(io::Error::other(
            "SSID harus 1–32 byte tanpa karakter kontrol atau awalan '-'",
        ));
    }
    let (path, _lock) = session(interface)?;
    let original = active(interface)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)
        .map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                io::Error::other("sesi sebelumnya masih tersimpan; jalankan wifi disconnect dulu")
            } else {
                e
            }
        })?;
    file.write_all(original.as_bytes())?;
    file.sync_all()?;
    File::open(
        path.parent()
            .ok_or_else(|| io::Error::other("direktori sesi tidak valid"))?,
    )?
    .sync_all()?;
    let connected = (|| {
        let status = Command::new("nmcli")
            .args([
                "--ask", "--wait", "30", "device", "wifi", "connect", ssid, "ifname", interface,
            ])
            .status()?;
        if !status.success() {
            return Err(io::Error::other("penyambungan Wi-Fi gagal atau dibatalkan"));
        }
        let current = active(interface)?;
        let output = Command::new("nmcli")
            .args([
                "--wait",
                "10",
                "--escape",
                "no",
                "-g",
                "802-11-wireless.ssid",
                "connection",
                "show",
                "uuid",
                &current,
            ])
            .output()?;
        if !output.status.success()
            || String::from_utf8_lossy(&output.stdout).trim_end_matches('\n') != ssid
        {
            return Err(io::Error::other(
                "koneksi ke SSID tujuan belum terverifikasi",
            ));
        }
        Ok(())
    })();
    if let Err(error) = connected {
        restore(interface, &original)?;
        fs::remove_file(path)?;
        return Err(error);
    }
    Ok(())
}

/// true jika sesi dipulihkan; false jika tidak ada catatan sesi dan koneksi tidak diubah.
pub fn disconnect_wifi(interface: &str) -> io::Result<bool> {
    let (path, _lock) = session(interface)?;
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let mut original = String::new();
    file.take(128).read_to_string(&mut original)?;
    if !uuid(&original) {
        return Err(io::Error::other(
            "catatan sesi tidak valid; koneksi tidak diubah",
        ));
    }
    restore(interface, &original)?;
    fs::remove_file(path)?;
    Ok(true)
}
