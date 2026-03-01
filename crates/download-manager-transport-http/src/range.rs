//! Helpers for HTTP range requests and Content-Disposition parsing

use download_manager_core::types::byte_range::ByteRange;

/// Build an HTTP `Range` header value from a [`ByteRange`]
///
/// # Examples
///
/// ```
/// use download_manager_core::types::byte_range::ByteRange;
/// use download_manager_transport_http::range::range_header_value;
///
/// let range = ByteRange::new(0, 499);
/// assert_eq!(range_header_value(&range), "bytes=0-499");
/// ```
#[must_use]
pub fn range_header_value(range: &ByteRange) -> String {
    format!("bytes={}-{}", range.start, range.end)
}

/// Extract a filename from a `Content-Disposition` header value
///
/// Supports RFC 5987 `filename*=` (preferred) and both `filename="quoted"`
/// and `filename=unquoted` forms.
#[must_use]
pub fn parse_content_disposition_filename(header: &str) -> Option<String> {
    // Try filename*= (RFC 5987) first — higher priority
    for part in header.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("filename*=") {
            // Format: charset'language'percent-encoded-value
            // e.g., UTF-8''my%20file.txt
            if let Some((_charset_lang, encoded)) = value.split_once("''") {
                return Some(percent_decode(encoded));
            }
        }
    }
    // Fall back to plain filename=
    for part in header.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("filename=") {
            let value = value.trim_matches('"');
            return Some(value.to_string());
        }
    }
    None
}

/// Percent-decode a string, handling `%XX` hex sequences
///
/// Malformed sequences (truncated `%` at end of string, or invalid hex
/// digits) are passed through literally. This matches browser behavior
/// for Content-Disposition filenames.
fn percent_decode(input: &str) -> String {
    let mut result = Vec::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = bytes[i + 1];
            let lo = bytes[i + 2];
            if let (Some(h), Some(l)) = (hex_digit(hi), hex_digit(lo)) {
                result.push(h << 4 | l);
                i += 3;
                continue;
            }
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
}

/// Convert an ASCII hex digit to its numeric value
const fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_header_value() {
        let range = ByteRange::new(0, 499);
        assert_eq!(range_header_value(&range), "bytes=0-499");
    }

    #[test]
    fn test_parse_content_disposition_quoted() {
        let header = "attachment; filename=\"report.pdf\"";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("report.pdf".to_string())
        );
    }

    #[test]
    fn test_parse_content_disposition_unquoted() {
        let header = "attachment; filename=report.pdf";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("report.pdf".to_string())
        );
    }

    #[test]
    fn test_parse_content_disposition_missing() {
        let header = "inline";
        assert_eq!(parse_content_disposition_filename(header), None);
    }

    #[test]
    fn test_parse_content_disposition_rfc5987() {
        let header = "attachment; filename*=UTF-8''my%20file.txt";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("my file.txt".to_string())
        );
    }

    #[test]
    fn test_rfc5987_takes_priority_over_plain() {
        let header = "attachment; filename=\"fallback.txt\"; filename*=UTF-8''preferred.txt";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("preferred.txt".to_string())
        );
    }

    #[test]
    fn percent_decode_multibyte_utf8() {
        let header = "attachment; filename*=UTF-8''caf%C3%A9.txt";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("caf\u{00e9}.txt".to_string())
        );
    }

    #[test]
    fn percent_decode_invalid_hex_passes_through() {
        let header = "attachment; filename*=UTF-8''file%ZZname.txt";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("file%ZZname.txt".to_string())
        );
    }

    #[test]
    fn percent_decode_truncated_percent_at_end() {
        let header = "attachment; filename*=UTF-8''file%2";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("file%2".to_string())
        );
    }

    #[test]
    fn percent_decode_bare_percent_at_end() {
        let header = "attachment; filename*=UTF-8''file%";
        assert_eq!(
            parse_content_disposition_filename(header),
            Some("file%".to_string())
        );
    }
}
