//! Model domain dan kontrak PrintHub, tanpa I/O atau dependensi transport.

mod document;
mod endpoint;
mod model;

pub use document::{Document, MAX_DOCUMENT_BYTES};
pub use endpoint::Endpoint;
pub use model::*;

use std::{fmt, time::Duration};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidEndpoint,
    InvalidIdentifier,
    InvalidTimeout,
    Unavailable,
    TimedOut,
    AccessDenied,
    AuthenticationRequired,
    Unsupported,
    InvalidResponse,
    InvalidDocument,
    DocumentTooLarge,
    UnsupportedFormat,
    UnsupportedOption(&'static str),
    PrintRejected(u16),
    SubmissionUncertain,
    CancellationUncertain,
    JobNotFound,
    JobRejected(u16),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidEndpoint => "endpoint printer tidak valid atau belum didukung",
            Self::InvalidIdentifier => "identitas perangkat tidak valid",
            Self::InvalidTimeout => "timeout harus lebih dari nol",
            Self::Unavailable => "printer tidak tersedia",
            Self::TimedOut => "operasi melewati batas waktu",
            Self::AccessDenied => "akses ditolak",
            Self::AuthenticationRequired => "printer meminta autentikasi; autentikasi printer belum tersedia",
            Self::Unsupported => "operasi belum didukung",
            Self::InvalidResponse => "respons printer tidak valid",
            Self::InvalidDocument => "dokumen kosong, format belum didukung, atau signature/end marker PDF/JPEG tidak valid",
            Self::DocumentTooLarge => "dokumen melebihi batas 32 MiB",
            Self::UnsupportedFormat => "format dokumen tidak dilaporkan didukung printer; periksa capabilities atau gunakan file berformat yang didukung",
            Self::SubmissionUncertain => "hasil pengiriman tidak pasti; pekerjaan mungkin sudah diterima. Periksa printer sebelum mengirim ulang agar tidak tercetak dua kali",
            Self::CancellationUncertain => "hasil pembatalan tidak pasti; periksa job status sebelum mencoba lagi",
            Self::JobNotFound => "job tidak ditemukan atau riwayatnya sudah dihapus; periksa URI printer dan job-id",
            Self::JobRejected(status) => return write!(f, "printer menolak operasi job (IPP 0x{status:04x}); periksa status job dan izin pengguna"),
            Self::UnsupportedOption(name) => return write!(f, "opsi {name} tidak didukung atau belum diketahui; periksa capabilities"),
            Self::PrintRejected(status) => return write!(f, "printer menolak Print-Job (IPP 0x{status:04x}); periksa format dan opsi"),
        })
    }
}

impl std::error::Error for Error {}

/// Batas waktu nonnol untuk satu operasi; implementasi wajib menghormatinya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timeout(Duration);

impl Timeout {
    pub fn new(duration: Duration) -> Result<Self, Error> {
        if duration.is_zero() {
            return Err(Error::InvalidTimeout);
        }
        Ok(Self(duration))
    }

    pub fn duration(self) -> Duration {
        self.0
    }
}

pub trait DiscoveryProvider {
    /// Tidak ada perangkat adalah hasil normal berupa daftar kosong.
    fn discover(&self, timeout: Timeout) -> Result<Vec<Printer>, Error>;
}

pub trait PrinterBackend {
    /// Snapshot status dari printer; tidak menunggu job selesai.
    fn job_status(&self, job: &JobIdentity, timeout: Timeout) -> Result<Job, Error>;
    /// Sukses berarti permintaan pembatalan diterima, bukan job sudah berhenti.
    fn cancel_job(&self, job: &JobIdentity, timeout: Timeout) -> Result<(), Error>;
    /// Hanya membaca informasi dan kapabilitas, tanpa mengirim job.
    fn inspect(&self, endpoint: &Endpoint, timeout: Timeout) -> Result<Printer, Error>;
    /// Pengiriman satu kali; sukses berarti diterima, bukan selesai dicetak.
    fn print(
        &self,
        endpoint: &Endpoint,
        document: &Document,
        options: &PrintOptions,
        timeout: Timeout,
    ) -> Result<JobIdentity, Error>;
}
