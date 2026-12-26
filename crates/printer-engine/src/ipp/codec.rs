use super::*;

// RFC 8010 §§3–4 dan RFC 8011 §4.2.5: IPP/1.1, Get-Printer-Attributes (0x000b).
const ATTRIBUTES: [&str; 9] = [
    "printer-name",
    "printer-make-and-model",
    "printer-state",
    "document-format-supported",
    "media-supported",
    "copies-supported",
    "sides-supported",
    "print-color-mode-supported",
    "color-supported",
];

pub(super) fn request(endpoint: &Endpoint) -> Vec<u8> {
    let mut bytes = request_start(endpoint, 11);
    for (index, name) in ATTRIBUTES.iter().enumerate() {
        attribute(
            &mut bytes,
            0x44,
            if index == 0 {
                "requested-attributes"
            } else {
                ""
            },
            name.as_bytes(),
        );
    }
    bytes.push(3);
    bytes
}

fn request_start(endpoint: &Endpoint, operation: u8) -> Vec<u8> {
    let mut bytes = vec![1, 1, 0, operation, 0, 0, 0, 1, 1];
    for (tag, name, value) in [
        (0x47, "attributes-charset", "utf-8"),
        (0x48, "attributes-natural-language", "en"),
        (0x45, "printer-uri", endpoint.as_str()),
    ] {
        attribute(&mut bytes, tag, name, value.as_bytes());
    }
    bytes
}

pub(super) fn print_request(
    endpoint: &Endpoint,
    document: &Document,
    options: &PrintOptions,
) -> Vec<u8> {
    // RFC 8011 §4.2.1: Print-Job 0x0002, fidelity meminta penolakan opsi unsupported.
    let mut bytes = request_start(endpoint, 2);
    attribute(
        &mut bytes,
        0x49,
        "document-format",
        document.media_type().as_bytes(),
    );
    attribute(&mut bytes, 0x22, "ipp-attribute-fidelity", &[1]);
    if options != &PrintOptions::default() {
        bytes.push(2);
        if let Some(copies) = options.copies {
            attribute(
                &mut bytes,
                0x21,
                "copies",
                &(copies.get() as i32).to_be_bytes(),
            );
        }
        for (name, value) in [
            ("media", &options.media),
            ("sides", &options.sides),
            ("print-color-mode", &options.color_mode),
        ] {
            if let Some(value) = value {
                attribute(&mut bytes, 0x44, name, value.as_bytes());
            }
        }
    }
    bytes.push(3);
    bytes
}

fn attribute(bytes: &mut Vec<u8>, tag: u8, name: &str, value: &[u8]) {
    bytes.push(tag);
    bytes.extend_from_slice(&(name.len() as u16).to_be_bytes());
    bytes.extend_from_slice(name.as_bytes());
    bytes.extend_from_slice(&(value.len() as u16).to_be_bytes());
    bytes.extend_from_slice(value);
}

pub(super) fn job_request(job: &JobIdentity, cancel: bool) -> Result<Vec<u8>, Error> {
    let id = i32::try_from(job.id.get()).map_err(|_| Error::InvalidIdentifier)?;
    // RFC 8011 §§4.3.3–4.3.4: target printer-uri + job-id, tidak mengikuti job-uri.
    let mut bytes = request_start(&job.printer, if cancel { 8 } else { 9 });
    attribute(&mut bytes, 0x21, "job-id", &id.to_be_bytes());
    if !cancel {
        for (index, name) in ["job-id", "job-uri", "job-state"].iter().enumerate() {
            attribute(
                &mut bytes,
                0x44,
                if index == 0 {
                    "requested-attributes"
                } else {
                    ""
                },
                name.as_bytes(),
            );
        }
    }
    bytes.push(3);
    Ok(bytes)
}

fn job_result(status: u16) -> Result<(), Error> {
    match status {
        0..=2 => Ok(()),
        0x0402 => Err(Error::AuthenticationRequired),
        0x0401 | 0x0403 => Err(Error::AccessDenied),
        0x0406 | 0x0407 => Err(Error::JobNotFound),
        0x0501 => Err(Error::Unsupported),
        0x0400..=0x05ff => Err(Error::JobRejected(status)),
        _ => Err(Error::InvalidResponse),
    }
}

pub(super) fn job_response(job: &JobIdentity, bytes: &[u8]) -> Result<Job, Error> {
    let (status, attributes) = parse(bytes, 2)?;
    job_result(status)?;
    let identity = job_identity(&job.printer, &attributes)?;
    if identity.id != job.id {
        return Err(Error::InvalidResponse);
    }
    let state = single(&attributes, "job-state", &[0x23])?
        .map(integer)
        .transpose()?;
    let status = match state {
        Some(3) => JobStatus::Pending,
        Some(4) => JobStatus::Held,
        Some(5) => JobStatus::Processing,
        Some(6) => JobStatus::Stopped,
        Some(7) => JobStatus::Canceled,
        Some(8) => JobStatus::Aborted,
        Some(9) => JobStatus::Completed,
        Some(value) if value < 1 => return Err(Error::InvalidResponse),
        value => JobStatus::Unknown(value.map(|n| n.to_string())),
    };
    Ok(Job { identity, status })
}

pub(super) fn cancel_response(bytes: &[u8]) -> Result<(), Error> {
    let (status, _) = parse(bytes, 2)?;
    job_result(status)
}

struct Value<'a> {
    tag: u8,
    bytes: &'a [u8],
}
type Attributes<'a> = BTreeMap<&'a str, Vec<Value<'a>>>;

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], Error> {
        let value = self.0.get(..count).ok_or(Error::InvalidResponse)?;
        self.0 = &self.0[count..];
        Ok(value)
    }
    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    fn field(&mut self) -> Result<&'a [u8], Error> {
        let length = self.take(2)?;
        self.take(u16::from_be_bytes([length[0], length[1]]) as usize)
    }
}

fn parse(bytes: &[u8], object_group: u8) -> Result<(u16, Attributes<'_>), Error> {
    if bytes.len() > MAX_RESPONSE as usize {
        return Err(Error::InvalidResponse);
    }
    let mut reader = Reader(bytes);
    let header = reader.take(8)?;
    if header[..2] != [1, 1] || header[4..8] != [0, 0, 0, 1] {
        return Err(Error::InvalidResponse);
    }
    let status = u16::from_be_bytes([header[2], header[3]]);
    let mut group = 0;
    let mut name = "";
    let mut operation = Attributes::new();
    let mut printer = Attributes::new();
    let mut unsupported = Attributes::new();
    for count in 0..=4096 {
        let tag = reader.byte()?;
        match tag {
            3 => {
                if !reader.0.is_empty() || group == 0 {
                    return Err(Error::InvalidResponse);
                }
                break;
            }
            1 if group == 0 => {
                group = 1;
                name = "";
                continue;
            }
            5 if group == 1 => {
                group = 5;
                name = "";
                continue;
            }
            tag if tag == object_group && (group == 1 || group == 5) => {
                group = object_group;
                name = "";
                continue;
            }
            0..=0x0f => return Err(Error::InvalidResponse),
            _ => {}
        }
        if count == 4096 || group == 0 || tag == 0x7f {
            return Err(Error::InvalidResponse);
        }
        let field = reader.field()?;
        let attributes = if group == 1 {
            &mut operation
        } else if group == 5 {
            &mut unsupported
        } else {
            &mut printer
        };
        if !field.is_empty() {
            name = std::str::from_utf8(field).map_err(|_| Error::InvalidResponse)?;
            if group == 1
                && operation_prefix(attributes.len()).is_some_and(|expected| name != expected)
            {
                return Err(Error::InvalidResponse);
            }
            if name.len() > 255
                || !name
                    .bytes()
                    .all(|v| v.is_ascii_lowercase() || v.is_ascii_digit() || v == b'-')
                || attributes.contains_key(name)
            {
                return Err(Error::InvalidResponse);
            }
        } else if name.is_empty() {
            return Err(Error::InvalidResponse);
        }
        let value = reader.field()?;
        if (0x10..=0x1f).contains(&tag) && !value.is_empty() {
            return Err(Error::InvalidResponse);
        }
        let values = attributes.entry(name).or_default();
        if let Some(previous) = values.first()
            && (previous.tag != tag || (0x10..=0x1f).contains(&tag))
        {
            return Err(Error::InvalidResponse);
        }
        values.push(Value { tag, bytes: value });
    }
    let charset =
        string(&operation, "attributes-charset", &[0x47])?.ok_or(Error::InvalidResponse)?;
    if !charset.eq_ignore_ascii_case("utf-8")
        || string(&operation, "attributes-natural-language", &[0x48])?.is_none()
    {
        return Err(Error::InvalidResponse);
    }
    Ok((status, printer))
}

pub(super) fn response(endpoint: &Endpoint, bytes: &[u8]) -> Result<Printer, Error> {
    let (status, printer) = parse(bytes, 4)?;
    match status {
        0..=2 => {}
        0x0402 => return Err(Error::AuthenticationRequired),
        0x0401 | 0x0403 => return Err(Error::AccessDenied),
        0x0501 => return Err(Error::Unsupported),
        _ => return Err(Error::InvalidResponse),
    }
    let state = single(&printer, "printer-state", &[0x23])?
        .map(integer)
        .transpose()?;
    if state.is_some_and(|v| v < 1) {
        return Err(Error::InvalidResponse);
    }
    let status = match state {
        Some(3) => PrinterStatus::Idle,
        Some(4) => PrinterStatus::Processing,
        Some(5) => PrinterStatus::Stopped,
        value => PrinterStatus::Unknown(value.map(|n| n.to_string())),
    };
    let copies = single(&printer, "copies-supported", &[0x33])?
        .map(|v| {
            let bytes: [u8; 8] = v.bytes.try_into().map_err(|_| Error::InvalidResponse)?;
            let low =
                i32::from_be_bytes(bytes[..4].try_into().map_err(|_| Error::InvalidResponse)?);
            let high =
                i32::from_be_bytes(bytes[4..].try_into().map_err(|_| Error::InvalidResponse)?);
            if low < 1 || high < low {
                return Err(Error::InvalidResponse);
            }
            Ok(NonZeroU32::new(low as u32).ok_or(Error::InvalidResponse)?
                ..=NonZeroU32::new(high as u32).ok_or(Error::InvalidResponse)?)
        })
        .transpose()?;
    let color_modes = strings(&printer, "print-color-mode-supported", &[0x44])?;
    let color = single(&printer, "color-supported", &[0x22])?
        .map(|v| match v.bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Error::InvalidResponse),
        })
        .transpose()?;
    Ok(Printer {
        id: DeviceId::new(endpoint.as_str())?,
        endpoint: endpoint.clone(),
        name: string(&printer, "printer-name", &[0x42, 0x36])?,
        make_and_model: string(&printer, "printer-make-and-model", &[0x41, 0x35])?,
        status,
        capabilities: Capabilities {
            document_formats: strings(&printer, "document-format-supported", &[0x49])?,
            media: strings(&printer, "media-supported", &[0x44, 0x42, 0x36])?,
            copies,
            sides: strings(&printer, "sides-supported", &[0x44])?,
            color_modes,
            color_supported: color,
        },
    })
}

pub(super) fn print_response(endpoint: &Endpoint, bytes: &[u8]) -> Result<JobIdentity, Error> {
    let (status, attributes) = parse(bytes, 2)?;
    if (0x0400..=0x05ff).contains(&status) {
        return Err(Error::PrintRejected(status));
    }
    // Fidelity diminta: ignored/substituted settings tidak dilaporkan sebagai sukses biasa.
    if status != 0 {
        return Err(Error::InvalidResponse);
    }
    job_identity(endpoint, &attributes)
}

fn job_identity(endpoint: &Endpoint, attributes: &Attributes<'_>) -> Result<JobIdentity, Error> {
    let id = single(attributes, "job-id", &[0x21])?.ok_or(Error::InvalidResponse)?;
    let id = integer(id)?;
    if id < 1 {
        return Err(Error::InvalidResponse);
    }
    let uri = string(attributes, "job-uri", &[0x45])?
        .map(|value| Endpoint::parse(&value).map_err(|_| Error::InvalidResponse))
        .transpose()?;
    Ok(JobIdentity {
        printer: endpoint.clone(),
        id: NonZeroU32::new(id as u32).ok_or(Error::InvalidResponse)?,
        uri,
    })
}

fn operation_prefix(index: usize) -> Option<&'static str> {
    ["attributes-charset", "attributes-natural-language"]
        .get(index)
        .copied()
}

fn known<'a>(
    attributes: &'a Attributes<'a>,
    name: &str,
    tags: &[u8],
) -> Result<Option<&'a [Value<'a>]>, Error> {
    let Some(values) = attributes.get(name) else {
        return Ok(None);
    };
    if values.len() == 1 && (0x10..=0x1f).contains(&values[0].tag) {
        return Ok(None);
    }
    if values.iter().any(|v| !tags.contains(&v.tag)) {
        return Err(Error::InvalidResponse);
    }
    Ok(Some(values))
}
fn single<'a>(
    attributes: &'a Attributes<'a>,
    name: &str,
    tags: &[u8],
) -> Result<Option<&'a Value<'a>>, Error> {
    known(attributes, name, tags)?
        .map(|v| {
            if v.len() == 1 {
                Ok(&v[0])
            } else {
                Err(Error::InvalidResponse)
            }
        })
        .transpose()
}
fn text(value: &Value<'_>) -> Result<String, Error> {
    let bytes = if matches!(value.tag, 0x35 | 0x36) {
        let mut reader = Reader(value.bytes);
        let language = reader.field()?;
        if language.is_empty() || !language.is_ascii() {
            return Err(Error::InvalidResponse);
        }
        let text = reader.field()?;
        if !reader.0.is_empty() {
            return Err(Error::InvalidResponse);
        }
        text
    } else {
        value.bytes
    };
    if bytes.is_empty() || bytes.len() > 1023 {
        return Err(Error::InvalidResponse);
    }
    if matches!(value.tag, 0x44 | 0x47 | 0x48 | 0x49)
        && (!bytes.is_ascii() || bytes.iter().any(|v| v.is_ascii_control()))
    {
        return Err(Error::InvalidResponse);
    }
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| Error::InvalidResponse)
}
fn strings(
    attributes: &Attributes<'_>,
    name: &str,
    tags: &[u8],
) -> Result<Option<Vec<String>>, Error> {
    known(attributes, name, tags)?
        .map(|values| values.iter().map(text).collect())
        .transpose()
}
fn string(attributes: &Attributes<'_>, name: &str, tags: &[u8]) -> Result<Option<String>, Error> {
    single(attributes, name, tags)?.map(text).transpose()
}
fn integer(value: &Value<'_>) -> Result<i32, Error> {
    Ok(i32::from_be_bytes(
        value.bytes.try_into().map_err(|_| Error::InvalidResponse)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    mod support {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/support/fixtures.rs"
        ));
    }

    fn parse(bytes: &[u8]) -> Result<Printer, Error> {
        response(
            &Endpoint::parse("ipp://printer.example/ipp/test").unwrap(),
            bytes,
        )
    }

    #[test]
    fn every_truncation_and_trailing_bytes_are_rejected() {
        let bytes = support::complete_response();
        assert!(parse(&bytes).is_ok());
        for end in 0..bytes.len() {
            assert_eq!(
                parse(&bytes[..end]),
                Err(Error::InvalidResponse),
                "offset {end}"
            );
        }
        let mut bytes = bytes;
        bytes.push(0);
        assert_eq!(parse(&bytes), Err(Error::InvalidResponse));
    }

    #[test]
    fn validates_header_status_tags_cardinality_and_value_encoding() {
        for offset in [0, 1, 4, 7] {
            let mut reply = support::complete_response();
            reply[offset] = 9;
            assert_eq!(parse(&reply), Err(Error::InvalidResponse));
        }
        for (code, error) in [
            (0x0401u16, Error::AccessDenied),
            (0x0402, Error::AuthenticationRequired),
            (0x0501, Error::Unsupported),
            (0x0500, Error::InvalidResponse),
        ] {
            let mut reply = support::response();
            reply[2..4].copy_from_slice(&code.to_be_bytes());
            reply.push(3);
            assert_eq!(parse(&reply), Err(error));
        }
        for (tag, name, value) in [
            (0x33, "copies-supported", &[0, 0, 0, 0, 0, 0, 0, 2][..]),
            (0x33, "copies-supported", &[0, 0, 0, 3, 0, 0, 0, 2][..]),
            (0x33, "copies-supported", &[0, 0, 0, 1][..]),
            (0x23, "printer-state", &[3][..]),
            (0x22, "color-supported", &[2][..]),
            (0x49, "document-format-supported", &[255][..]),
            (0x42, "printer-name", &[255][..]),
            (0x12, "media-supported", b"invalid"),
            (0x44, "printer-state", b"idle"),
            (0x44, "", b"orphan"),
        ] {
            let mut reply = support::response();
            support::attribute(&mut reply, tag, name, value);
            reply.push(3);
            assert_eq!(parse(&reply), Err(Error::InvalidResponse), "{name}");
        }
        let mut reply = support::complete_response();
        reply.pop();
        support::attribute(&mut reply, 0x42, "printer-name", b"duplicate");
        reply.push(3);
        assert_eq!(parse(&reply), Err(Error::InvalidResponse));
    }

    #[test]
    fn supports_localized_names_and_limits_attribute_count() {
        let mut reply = support::response();
        support::attribute(&mut reply, 0x36, "printer-name", b"\0\x02en\0\x04Test");
        reply.push(3);
        assert_eq!(parse(&reply).unwrap().name.as_deref(), Some("Test"));
        let mut reply = support::response();
        for index in 0..4096 {
            support::attribute(
                &mut reply,
                0x44,
                if index == 0 { "future" } else { "" },
                b"x",
            );
        }
        reply.push(3);
        assert_eq!(parse(&reply), Err(Error::InvalidResponse));
    }
}
