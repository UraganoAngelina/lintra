//! Explicit encoding checks and diagnostic rendering. Source bytes stay unchanged.
pub use crate::domain::DiagnosticValue;
use crate::schema::compiled::EncodingSpec;
use std::borrow::Cow;

// Unicode/Microsoft mapping 2.01, CP1252.TXT (1998-04-15):
// https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT
// Undefined entries are retained as replacement + exact raw hex, not guessed.
const CP1252_SPECIAL: [Option<char>; 32] = [
    Some('\u{20ac}'),
    None,
    Some('\u{201a}'),
    Some('\u{0192}'),
    Some('\u{201e}'),
    Some('\u{2026}'),
    Some('\u{2020}'),
    Some('\u{2021}'),
    Some('\u{02c6}'),
    Some('\u{2030}'),
    Some('\u{0160}'),
    Some('\u{2039}'),
    Some('\u{0152}'),
    None,
    Some('\u{017d}'),
    None,
    None,
    Some('\u{2018}'),
    Some('\u{2019}'),
    Some('\u{201c}'),
    Some('\u{201d}'),
    Some('\u{2022}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    Some('\u{02dc}'),
    Some('\u{2122}'),
    Some('\u{0161}'),
    Some('\u{203a}'),
    Some('\u{0153}'),
    None,
    Some('\u{017e}'),
    Some('\u{0178}'),
];

/// Validate representation without decoding into owned text or changing bytes.
/// None is an unsupported profile, not malformed data. The existing mapping
/// is authoritative for the five undefined CP1252 bytes; ISO-8859-1 maps all 256.
pub(crate) fn is_valid_encoded_text(bytes: &[u8], encoding: &EncodingSpec) -> Option<bool> {
    match encoding {
        EncodingSpec::Utf8 => Some(std::str::from_utf8(bytes).is_ok()),
        EncodingSpec::Iso8859_1 => Some(true),
        EncodingSpec::Windows1252 => Some(bytes.iter().all(|&byte| {
            !(0x80..=0x9f).contains(&byte) || CP1252_SPECIAL[usize::from(byte - 0x80)].is_some()
        })),
        EncodingSpec::Other(_) => None,
    }
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::new();
    for (index, &byte) in bytes.iter().enumerate() {
        if index > 0 {
            output.push(' ');
        }
        output.push(char::from(DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    output
}
fn escaped_display(text: &str) -> (String, bool) {
    let mut display = String::new();
    let mut changed = false;
    for ch in text.chars() {
        let escape = match ch {
            '\\' => Some("\\\\"),
            '\n' => Some("\\n"),
            '\r' => Some("\\r"),
            '\t' => Some("\\t"),
            '\0' => Some("\\0"),
            _ => None,
        };
        if let Some(escape) = escape {
            display.push_str(escape);
            changed = true;
        } else if ch.is_control() {
            display.extend(ch.escape_default());
            changed = true;
        } else {
            display.push(ch);
        }
    }
    (display, changed)
}

/// The text received, for the exported columns (R3.6). `display` escapes
/// backslashes and controls for reading; the exact bytes are in `raw_hex`. A
/// value whose bytes were not decoded as UTF-8 keeps its display (DET §34).
pub(crate) fn original_text(value: &DiagnosticValue) -> Cow<'_, str> {
    value
        .raw_hex
        .as_ref()
        .and_then(|hex| {
            hex.split(' ')
                .map(|byte| u8::from_str_radix(byte, 16).ok())
                .collect::<Option<Vec<_>>>()
        })
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|text| escaped_display(text).0 == value.display)
        .map_or(Cow::Borrowed(value.display.as_str()), Cow::Owned)
}

/// Rendering is explicitly selected by the caller and intended for diagnostics.
/// Controls/backslashes are escaped; lossy or escaped values include exact hex.
/// Unknown profiles use byte escapes and hex instead of silently decoding as UTF-8.
pub fn render_diagnostic_value(bytes: &[u8], encoding: &EncodingSpec) -> DiagnosticValue {
    let (decoded, lossy) = match encoding {
        EncodingSpec::Utf8 => match std::str::from_utf8(bytes) {
            Ok(text) => (text.to_owned(), false),
            Err(_) => (String::from_utf8_lossy(bytes).into_owned(), true),
        },
        EncodingSpec::Iso8859_1 => (bytes.iter().copied().map(char::from).collect(), false),
        EncodingSpec::Windows1252 => {
            let mut text = String::new();
            let mut lossy = false;
            for &byte in bytes {
                if (0x80..=0x9f).contains(&byte) {
                    match CP1252_SPECIAL[usize::from(byte - 0x80)] {
                        Some(ch) => text.push(ch),
                        None => {
                            text.push('\u{fffd}');
                            lossy = true;
                        }
                    }
                } else {
                    text.push(char::from(byte));
                }
            }
            (text, lossy)
        }
        EncodingSpec::Other(_) => {
            return DiagnosticValue {
                display: bytes
                    .iter()
                    .flat_map(|byte| std::ascii::escape_default(*byte))
                    .map(char::from)
                    .collect(),
                raw_hex: Some(hex(bytes)),
            };
        }
    };
    let (display, escaped) = escaped_display(&decoded);
    DiagnosticValue {
        display,
        raw_hex: (lossy || escaped).then(|| hex(bytes)),
    }
}
