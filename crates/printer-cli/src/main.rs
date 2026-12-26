mod job;
mod print;

use std::{env, process::ExitCode, time::Duration};

use printer_core::{DiscoveryProvider, Endpoint, PrinterBackend, PrinterStatus, Timeout};
use printer_engine::{IppBackend, MdnsDiscovery, connect_wifi, disconnect_wifi, list_wifi};

enum Command {
    Help,
    Discover(Timeout),
    Manual(Endpoint),
    Print(print::PrintCommand),
    Job(job::JobCommand),
    Inspect {
        endpoint: Endpoint,
        timeout: Timeout,
        capabilities: bool,
    },
    WifiList,
    WifiConnect {
        interface: String,
        ssid: String,
    },
    WifiDisconnect(String),
}

fn parse(args: &[String]) -> Result<Command, &'static str> {
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        []
        | ["--help" | "-h"]
        | [
            "discover" | "info" | "capabilities" | "print",
            "--help" | "-h",
        ]
        | ["wifi" | "job", "--help" | "-h"]
        | ["job", "status" | "cancel", "--help" | "-h"] => Ok(Command::Help),
        ["job", args @ ..] => job::parse(args).map(Command::Job),
        ["print", args @ ..] => print::parse(
            args.iter()
                .map(|s| (*s).to_owned())
                .collect::<Vec<_>>()
                .as_slice(),
        )
        .map(Command::Print),
        ["wifi", "list"] => Ok(Command::WifiList),
        [command @ ("info" | "capabilities"), "--uri", uri] => inspect_command(command, uri, "5"),
        [
            command @ ("info" | "capabilities"),
            "--uri",
            uri,
            "--timeout",
            seconds,
        ] => inspect_command(command, uri, seconds),
        ["wifi", "connect", ssid, "--interface", interface] => Ok(Command::WifiConnect {
            interface: (*interface).into(),
            ssid: (*ssid).into(),
        }),
        ["wifi", "disconnect", "--interface", interface] => {
            Ok(Command::WifiDisconnect((*interface).into()))
        }
        ["discover"] => Ok(Command::Discover(
            Timeout::new(Duration::from_secs(5)).map_err(|_| "Timeout tidak valid.")?,
        )),
        ["discover", "--timeout", seconds] => {
            if !seconds.bytes().all(|b| b.is_ascii_digit()) {
                return Err("Timeout harus berupa bilangan bulat 1–60 detik.");
            }
            let seconds = seconds
                .parse::<u64>()
                .ok()
                .filter(|n| (1..=60).contains(n))
                .ok_or("Timeout harus berupa bilangan bulat 1–60 detik.")?;
            Ok(Command::Discover(
                Timeout::new(Duration::from_secs(seconds)).map_err(|_| "Timeout tidak valid.")?,
            ))
        }
        ["discover", "--uri", uri] => Endpoint::parse(uri)
            .map(Command::Manual)
            .map_err(|_| "URI printer tidak valid atau belum didukung."),
        _ => Err("Argumen belum didukung. Gunakan printhub --help."),
    }
}

fn inspect_command(command: &str, uri: &str, seconds: &str) -> Result<Command, &'static str> {
    let seconds = seconds
        .parse::<u64>()
        .ok()
        .filter(|n| (1..=60).contains(n))
        .filter(|_| seconds.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("Timeout harus berupa bilangan bulat 1–60 detik.")?;
    Ok(Command::Inspect {
        endpoint: Endpoint::parse(uri)
            .map_err(|_| "URI printer tidak valid atau belum didukung.")?,
        timeout: Timeout::new(Duration::from_secs(seconds)).map_err(|_| "Timeout tidak valid.")?,
        capabilities: command == "capabilities",
    })
}

fn show_list(label: &str, values: &Option<Vec<String>>) {
    match values {
        None => println!("{label}: unknown"),
        Some(values) => println!(
            "{label}: [{}]",
            values
                .iter()
                .map(|v| v.escape_debug().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn main() -> ExitCode {
    let args = match env::args_os()
        .skip(1)
        .map(|s| s.into_string())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(args) => args,
        Err(_) => {
            eprintln!("Argumen harus berupa UTF-8 yang valid.");
            return ExitCode::from(2);
        }
    };
    let command = match parse(&args) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help => {
            println!("PrintHub — aplikasi printer untuk Linux");
            println!("Penggunaan: printhub [--help | -h]");
            println!("  printhub discover [--timeout 5]    Cari printer IPP/IPPS (1–60 detik)");
            println!("  printhub discover --uri <URI>      Validasi alamat manual tanpa jaringan");
            println!("  printhub info --uri <URI> [--timeout 5]          Baca nama dan status IPP");
            println!("  printhub capabilities --uri <URI> [--timeout 5]  Baca kapabilitas IPP");
            println!(
                "  printhub wifi list                 Lihat Wi-Fi sekitar tanpa menyambungkan"
            );
            println!("  printhub print <FILE> --uri <URI> [--copies N] [--media KEYWORD]");
            println!("    [--sides KEYWORD] [--color-mode KEYWORD] [--timeout 30]");
            println!("  printhub job status --uri <URI> --id <ID> [--timeout 5]");
            println!(
                "  printhub job cancel --uri <URI> --id <ID> [--timeout 5]  Batalkan job terpilih"
            );
            println!("Print mengirim cetakan fisik PDF/JPEG, maksimal 32 MiB; USB belum tersedia.");
            println!("  printhub wifi connect <SSID> --interface <interface>");
            println!("  printhub wifi disconnect --interface <interface>   Kembali ke Wi-Fi awal");
        }
        Command::Print(command) => match command.run() {
            Ok(job) => {
                println!("Pekerjaan diterima printer: job-id {}", job.id);
                println!("Printer: {}", job.printer.as_str());
                if let Some(uri) = job.uri {
                    println!("Job URI: {}", uri.as_str());
                }
                println!(
                    "Diterima bukan berarti selesai dicetak; gunakan job status dengan URI printer dan ID tersebut."
                );
            }
            Err(error) => {
                eprintln!("Cetak gagal: {error}");
                return ExitCode::FAILURE;
            }
        },
        Command::Job(command) => {
            if let Err(error) = command.run() {
                eprintln!("Operasi job gagal: {error}");
                return ExitCode::FAILURE;
            }
        }
        Command::Manual(endpoint) => {
            println!("URI valid: {}", endpoint.as_str());
            println!("Koneksi belum diverifikasi; tidak ada akses jaringan atau pencetakan.");
        }
        Command::Inspect {
            endpoint,
            timeout,
            capabilities,
        } => {
            let printer = match IppBackend.inspect(&endpoint, timeout) {
                Ok(printer) => printer,
                Err(error) => {
                    eprintln!(
                        "Pemeriksaan IPP gagal: {error}. Periksa URI, jaringan, izin, dan sertifikat IPPS."
                    );
                    return ExitCode::FAILURE;
                }
            };
            println!("URI: {}", printer.endpoint.as_str());
            if capabilities {
                let caps = printer.capabilities;
                show_list("document-formats", &caps.document_formats);
                show_list("media", &caps.media);
                show_list("sides", &caps.sides);
                show_list("color-modes", &caps.color_modes);
                println!(
                    "color-supported: {}",
                    caps.color_supported
                        .map(|v| v.to_string())
                        .as_deref()
                        .unwrap_or("unknown")
                );
                match caps.copies {
                    Some(range) => println!("copies: {}–{}", range.start(), range.end()),
                    None => println!("copies: unknown"),
                }
            } else {
                println!(
                    "Nama: {}",
                    printer.name.as_deref().unwrap_or("unknown").escape_debug()
                );
                println!(
                    "Model: {}",
                    printer
                        .make_and_model
                        .as_deref()
                        .unwrap_or("unknown")
                        .escape_debug()
                );
                let status = match printer.status {
                    PrinterStatus::Idle => "idle".into(),
                    PrinterStatus::Processing => "processing".into(),
                    PrinterStatus::Stopped => "stopped".into(),
                    PrinterStatus::Unknown(value) => format!(
                        "unknown ({})",
                        value.as_deref().unwrap_or("absent").escape_debug()
                    ),
                };
                println!("Status: {status}");
            }
            println!("Atribut dibaca dari printer; tidak ada pekerjaan cetak yang dikirim.");
        }
        Command::WifiConnect { interface, ssid } => {
            println!(
                "Menyambungkan Wi-Fi tujuan. Internet dapat terputus sementara; password diminta oleh nmcli bila diperlukan."
            );
            if let Err(error) = connect_wifi(&interface, &ssid) {
                eprintln!("Gagal: {error}");
                return ExitCode::FAILURE;
            }
            println!(
                "Wi-Fi tujuan tersambung. Jalankan discover/info/capabilities/print selagi tersambung; setelah selesai, gunakan wifi disconnect --interface yang sama untuk kembali."
            );
        }
        Command::WifiDisconnect(interface) => match disconnect_wifi(&interface) {
            Ok(true) => println!("Koneksi Wi-Fi sebelumnya telah dipulihkan."),
            Ok(false) => {
                println!("Tidak ada sesi Wi-Fi PrintHub untuk interface ini; koneksi tidak diubah.")
            }
            Err(error) => {
                eprintln!("Pemulihan gagal: {error}");
                return ExitCode::FAILURE;
            }
        },
        Command::WifiList => match list_wifi() {
            Ok(networks) => {
                if networks.trim().is_empty() {
                    println!("Tidak ada jaringan Wi-Fi yang ditampilkan oleh NetworkManager.");
                }
                for line in networks.lines() {
                    println!("{}", line.escape_debug());
                }
                println!(
                    "Daftar Wi-Fi saja; identitas printer belum diverifikasi dan koneksi tidak diubah."
                );
            }
            Err(error) => {
                if error.kind() == std::io::ErrorKind::NotFound {
                    eprintln!(
                        "nmcli tidak ditemukan. Fitur wifi list memerlukan NetworkManager/nmcli di Linux."
                    );
                } else {
                    eprintln!("Gagal menampilkan Wi-Fi: {error}.");
                }
                return ExitCode::FAILURE;
            }
        },
        Command::Discover(timeout) => match MdnsDiscovery.discover(timeout) {
            Ok(printers) => {
                if printers.is_empty() {
                    println!(
                        "Tidak ada printer IPP/IPPS yang ditemukan. Periksa jaringan atau gunakan --uri."
                    );
                }
                for printer in printers {
                    println!(
                        "{}\t{}",
                        printer.name.as_deref().unwrap_or("Printer").escape_debug(),
                        printer.endpoint.as_str()
                    );
                }
                println!(
                    "Hasil berasal dari iklan jaringan; koneksi dan kesiapan cetak belum diverifikasi."
                );
            }
            Err(error) => {
                eprintln!("Pencarian gagal: {error}. Periksa izin jaringan dan multicast.");
                return ExitCode::FAILURE;
            }
        },
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_arguments_are_bounded_without_starting_network() {
        for (args, seconds) in [
            (vec!["discover"], 5),
            (vec!["discover", "--timeout", "1"], 1),
            (vec!["discover", "--timeout", "60"], 60),
        ] {
            let args = args.into_iter().map(str::to_owned).collect::<Vec<_>>();
            let Command::Discover(timeout) = parse(&args).unwrap() else {
                panic!("expected discover")
            };
            assert_eq!(timeout.duration(), Duration::from_secs(seconds));
        }
    }
}
