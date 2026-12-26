use printer_core::*;
use std::num::NonZeroU32;
const PDF: &[u8] = include_bytes!("../../../tests/fixtures/one-page.pdf");

#[test]
fn document_detection_bounds_and_debug_do_not_depend_on_filename() {
    let pdf = Document::new(PDF.to_vec()).unwrap();
    assert_eq!(pdf.media_type(), "application/pdf");
    assert_eq!(pdf.bytes(), PDF);
    let jpeg = Document::new(vec![255, 216, 255, 224, 0, 2, 255, 217]).unwrap();
    assert_eq!(jpeg.media_type(), "image/jpeg");
    assert!(!format!("{pdf:?}").contains("PrintHub simulator fixture"));
    for bytes in [
        vec![],
        b"text.txt".to_vec(),
        b"%PDF-1.7\ntruncated".to_vec(),
        b"%PDF-1.9\n%%EOF".to_vec(),
        vec![255, 216, 255, 224],
    ] {
        assert!(matches!(Document::new(bytes), Err(Error::InvalidDocument)));
    }
    assert!(matches!(
        Document::new(vec![0; MAX_DOCUMENT_BYTES + 1]),
        Err(Error::DocumentTooLarge)
    ));
    let mut maximum = vec![b' '; MAX_DOCUMENT_BYTES];
    maximum[..8].copy_from_slice(b"%PDF-1.7");
    maximum[MAX_DOCUMENT_BYTES - 5..].copy_from_slice(b"%%EOF");
    assert!(Document::new(maximum).is_ok());
}

fn capabilities() -> Capabilities {
    Capabilities {
        document_formats: Some(vec!["application/pdf".into()]),
        copies: Some(NonZeroU32::new(1).unwrap()..=NonZeroU32::new(5).unwrap()),
        media: Some(vec!["iso_a4_210x297mm".into()]),
        sides: Some(vec!["two-sided-long-edge".into()]),
        color_modes: Some(vec!["monochrome".into()]),
        color_supported: Some(false),
    }
}
#[test]
fn explicit_settings_require_reported_support_defaults_do_not_invent_values() {
    let doc = Document::new(PDF.to_vec()).unwrap();
    let options = PrintOptions {
        copies: NonZeroU32::new(2),
        media: Some("iso_a4_210x297mm".into()),
        sides: Some("two-sided-long-edge".into()),
        color_mode: Some("monochrome".into()),
    };
    assert_eq!(options.validate(&capabilities(), &doc), Ok(()));
    assert_eq!(
        PrintOptions::default().validate(&Capabilities::default(), &doc),
        Err(Error::UnsupportedFormat)
    );
    let mut caps = Capabilities {
        document_formats: Some(vec!["APPLICATION/PDF".into()]),
        ..Capabilities::default()
    };
    assert_eq!(PrintOptions::default().validate(&caps, &doc), Ok(()));
    assert_eq!(
        options.validate(&caps, &doc),
        Err(Error::UnsupportedOption("copies"))
    );
    caps.copies = capabilities().copies;
    assert_eq!(
        options.validate(&caps, &doc),
        Err(Error::UnsupportedOption("media"))
    );
    for (name, options) in [
        (
            "copies",
            PrintOptions {
                copies: NonZeroU32::new(6),
                ..PrintOptions::default()
            },
        ),
        (
            "media",
            PrintOptions {
                media: Some("na_letter_8.5x11in".into()),
                ..PrintOptions::default()
            },
        ),
        (
            "sides",
            PrintOptions {
                sides: Some("one-sided".into()),
                ..PrintOptions::default()
            },
        ),
        (
            "print-color-mode",
            PrintOptions {
                color_mode: Some("color".into()),
                ..PrintOptions::default()
            },
        ),
    ] {
        assert_eq!(
            options.validate(&capabilities(), &doc),
            Err(Error::UnsupportedOption(name))
        );
    }
    for text in ["", "bad\nvalue", "ümlaut", &"a".repeat(256)] {
        assert!(
            PrintOptions {
                media: Some(text.into()),
                ..PrintOptions::default()
            }
            .validate_syntax()
            .is_err()
        );
    }
    assert!(
        PrintOptions {
            copies: NonZeroU32::new(u32::MAX),
            ..PrintOptions::default()
        }
        .validate_syntax()
        .is_err()
    );
}
