use printer_core::{
    Document, Endpoint, Error, JobIdentity, MAX_DOCUMENT_BYTES, PrintOptions, PrinterBackend,
    Timeout,
};
use printer_engine::IppBackend;
use std::{
    collections::HashSet,
    fs::{self, File},
    io::Read,
    num::NonZeroU32,
    path::{Path, PathBuf},
    time::Duration,
};

pub(super) struct PrintCommand {
    path: PathBuf,
    endpoint: Endpoint,
    options: PrintOptions,
    timeout: Timeout,
}

pub(super) fn parse(args: &[String]) -> Result<PrintCommand, &'static str> {
    let (file, args) = args
        .split_first()
        .ok_or("Masukkan satu file PDF/JPEG dan --uri printer.")?;
    if file.is_empty() {
        return Err("Path dokumen kosong.");
    }
    let mut endpoint = None;
    let mut options = PrintOptions::default();
    let mut seconds = 30;
    let mut seen = HashSet::new();
    let (pairs, remainder) = args.as_chunks::<2>();
    for pair in pairs {
        let (flag, value) = (pair[0].as_str(), pair[1].as_str());
        if !seen.insert(flag) {
            return Err("Opsi print tidak boleh diulang.");
        }
        match flag {
            "--uri" => {
                endpoint = Some(
                    Endpoint::parse(value)
                        .map_err(|_| "URI printer tidak valid atau belum didukung.")?,
                )
            }
            "--copies" => {
                options.copies = Some(
                    value
                        .parse::<u32>()
                        .ok()
                        .filter(|_| value.bytes().all(|b| b.is_ascii_digit()))
                        .and_then(NonZeroU32::new)
                        .ok_or("Copies harus bilangan bulat positif.")?,
                )
            }
            "--media" => options.media = Some(value.into()),
            "--sides" => options.sides = Some(value.into()),
            "--color-mode" => options.color_mode = Some(value.into()),
            "--timeout" => {
                seconds = value
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=60).contains(n))
                    .filter(|_| value.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or("Timeout harus berupa bilangan bulat 1–60 detik.")?
            }
            _ => return Err("Opsi print belum didukung. Gunakan printhub --help."),
        }
    }
    if !remainder.is_empty() {
        return Err("Opsi print membutuhkan nilai.");
    }
    options
        .validate_syntax()
        .map_err(|_| "Nilai opsi print tidak valid atau di luar rentang IPP.")?;
    Ok(PrintCommand {
        path: PathBuf::from(file),
        endpoint: endpoint.ok_or("Print membutuhkan --uri printer eksplisit.")?,
        options,
        timeout: Timeout::new(Duration::from_secs(seconds)).map_err(|_| "Timeout tidak valid.")?,
    })
}

impl PrintCommand {
    pub(super) fn run(self) -> Result<JobIdentity, String> {
        let document = read_document(&self.path)?;
        IppBackend
            .print(&self.endpoint, &document, &self.options, self.timeout)
            .map_err(|error| error.to_string())
    }
}

fn read_document(path: &Path) -> Result<Document, String> {
    let metadata = fs::metadata(path)
        .map_err(|_| "Dokumen tidak dapat diakses; periksa path dan izin baca.".to_owned())?;
    if !metadata.is_file() {
        return Err("Dokumen harus berupa file biasa, bukan direktori atau pipe.".into());
    }
    if metadata.len() > MAX_DOCUMENT_BYTES as u64 {
        return Err(Error::DocumentTooLarge.to_string());
    }
    let file = File::open(path)
        .map_err(|_| "Dokumen tidak dapat dibuka; periksa izin baca.".to_owned())?;
    if !file
        .metadata()
        .map_err(|_| "Metadata dokumen tidak dapat dibaca.".to_owned())?
        .is_file()
    {
        return Err("Dokumen harus berupa file biasa.".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_DOCUMENT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Dokumen tidak dapat dibaca.".to_owned())?;
    Document::new(bytes).map_err(|error| error.to_string())
}
