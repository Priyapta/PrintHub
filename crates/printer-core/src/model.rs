use std::{num::NonZeroU32, ops::RangeInclusive};

use crate::{Endpoint, Error};

/// ID opaque dari discovery/adapter, bukan nama printer yang dapat berubah.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    pub fn new(value: &str) -> Result<Self, Error> {
        if value.trim().is_empty() || value.len() > 1023 || value.chars().any(char::is_control) {
            return Err(Error::InvalidIdentifier);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrinterStatus {
    Idle,
    Processing,
    Stopped,
    Unknown(Option<String>),
}

/// None berarti belum diketahui; Some(vec![]) berarti daftar kosong dilaporkan.
/// Nilai keyword/MIME yang belum dikenal tetap disimpan oleh adapter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Capabilities {
    pub document_formats: Option<Vec<String>>,
    pub media: Option<Vec<String>>,
    pub copies: Option<RangeInclusive<NonZeroU32>>,
    pub sides: Option<Vec<String>>,
    pub color_modes: Option<Vec<String>>,
    pub color_supported: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printer {
    pub id: DeviceId,
    pub endpoint: Endpoint,
    pub name: Option<String>,
    pub make_and_model: Option<String>,
    pub status: PrinterStatus,
    pub capabilities: Capabilities,
}

/// None membiarkan printer memakai default; opsi eksplisit wajib lulus validasi kapabilitas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrintOptions {
    pub copies: Option<NonZeroU32>,
    pub media: Option<String>,
    pub sides: Option<String>,
    pub color_mode: Option<String>,
}

/// Nomor job hanya bermakna pada printer yang mengeluarkannya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobIdentity {
    pub printer: Endpoint,
    pub id: NonZeroU32,
    pub uri: Option<Endpoint>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobStatus {
    Pending,
    Held,
    Processing,
    Stopped,
    Completed,
    Canceled,
    Aborted,
    Unknown(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub identity: JobIdentity,
    pub status: JobStatus,
}
