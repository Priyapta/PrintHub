pub fn attribute(target: &mut Vec<u8>, tag: u8, name: &str, value: &[u8]) {
    target.push(tag);
    target.extend((name.len() as u16).to_be_bytes());
    target.extend(name.as_bytes());
    target.extend((value.len() as u16).to_be_bytes());
    target.extend(value);
}

pub fn response() -> Vec<u8> {
    let mut bytes = vec![1, 1, 0, 0, 0, 0, 0, 1, 1];
    attribute(&mut bytes, 0x47, "attributes-charset", b"utf-8");
    attribute(&mut bytes, 0x48, "attributes-natural-language", b"en");
    bytes.push(4);
    bytes
}

pub fn complete_response() -> Vec<u8> {
    let mut bytes = response();
    for (tag, name, value) in [
        (0x42, "printer-name", b"Simulator\x1b[31m".as_slice()),
        (0x41, "printer-make-and-model", b"PrintHub synthetic device"),
        (0x23, "printer-state", &[0, 0, 0, 4]),
        (0x49, "document-format-supported", b"application/pdf"),
        (0x49, "", b"image/pwg-raster"),
        (0x44, "media-supported", b"iso_a4_210x297mm"),
        (0x33, "copies-supported", &[0, 0, 0, 1, 0, 0, 0, 12]),
        (0x44, "sides-supported", b"one-sided"),
        (0x44, "", b"two-sided-long-edge"),
        (0x44, "print-color-mode-supported", b"vendor-future-mode"),
        (0x22, "color-supported", &[1]),
    ] {
        attribute(&mut bytes, tag, name, value);
    }
    bytes.push(3);
    bytes
}
