use crate::{Capabilities, Error, PrintOptions};
use std::fmt;

pub const MAX_DOCUMENT_BYTES: usize = 32 * 1024 * 1024;

/// Dokumen dalam memori, tanpa nama file atau data pribadi dalam Debug.
pub struct Document {
    bytes: Vec<u8>,
    media_type: &'static str,
}

impl Document {
    pub fn new(bytes: Vec<u8>) -> Result<Self, Error> {
        if bytes.len() > MAX_DOCUMENT_BYTES {
            return Err(Error::DocumentTooLarge);
        }
        // shortcut: pemeriksaan signature/envelope saja; gunakan parser saat menambah rendering/konversi.
        let media_type = if bytes.starts_with(b"%PDF-") {
            let version = bytes.get(5..8).ok_or(Error::InvalidDocument)?;
            let tail = bytes
                .iter()
                .rposition(|b| !b.is_ascii_whitespace())
                .map(|i| &bytes[..=i])
                .ok_or(Error::InvalidDocument)?;
            if !(version[0] == b'1' && version[1] == b'.' && (b'0'..=b'7').contains(&version[2])
                || version == b"2.0")
                || !tail.ends_with(b"%%EOF")
            {
                return Err(Error::InvalidDocument);
            }
            "application/pdf"
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            if bytes.len() < 6 || !bytes.ends_with(&[0xff, 0xd9]) {
                return Err(Error::InvalidDocument);
            }
            "image/jpeg"
        } else {
            return Err(Error::InvalidDocument);
        };
        Ok(Self { bytes, media_type })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn media_type(&self) -> &'static str {
        self.media_type
    }
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Document")
            .field("length", &self.bytes.len())
            .field("media_type", &self.media_type)
            .finish()
    }
}

impl PrintOptions {
    pub fn validate(&self, capabilities: &Capabilities, document: &Document) -> Result<(), Error> {
        self.validate_syntax()?;
        if !capabilities
            .document_formats
            .as_ref()
            .is_some_and(|formats| {
                formats
                    .iter()
                    .any(|f| f.eq_ignore_ascii_case(document.media_type()))
            })
        {
            return Err(Error::UnsupportedFormat);
        }
        if let Some(copies) = self.copies
            && !capabilities
                .copies
                .as_ref()
                .is_some_and(|range| range.contains(&copies))
        {
            return Err(Error::UnsupportedOption("copies"));
        }
        for (name, requested, supported) in [
            ("media", &self.media, &capabilities.media),
            ("sides", &self.sides, &capabilities.sides),
            (
                "print-color-mode",
                &self.color_mode,
                &capabilities.color_modes,
            ),
        ] {
            if let Some(value) = requested
                && !supported.as_ref().is_some_and(|list| list.contains(value))
            {
                return Err(Error::UnsupportedOption(name));
            }
        }
        Ok(())
    }

    pub fn validate_syntax(&self) -> Result<(), Error> {
        if self.copies.is_some_and(|v| v.get() > i32::MAX as u32) {
            return Err(Error::UnsupportedOption("copies"));
        }
        for (name, value) in [
            ("media", &self.media),
            ("sides", &self.sides),
            ("print-color-mode", &self.color_mode),
        ] {
            if value.as_ref().is_some_and(|v| {
                v.is_empty()
                    || v.len() > 255
                    || !v.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_.".contains(&b)
                    })
            }) {
                return Err(Error::UnsupportedOption(name));
            }
        }
        Ok(())
    }
}
