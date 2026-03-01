//! Helpers for HTTP range requests and Content-Disposition parsing.

use download_manager_core::types::byte_range::ByteRange;

/// Build an HTTP `Range` header value from a [`ByteRange`].
pub fn range_header_value(range: &ByteRange) -> String {
    format!("bytes={}-{}", range.start, range.end)
}

/// Extract a filename from a `Content-Disposition` header value.
///
/// Supports RFC 5987 `filename*=` (preferred) and both `filename="quoted"`
/// and `filename=unquoted` forms.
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

/// Simple percent-decoding (handles %XX sequences).
fn percent_decode(input: &str) -> String {
    let mut result = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(byte) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""),
                16,
            ) {
                result.push(byte);
                i += 3;
                continue;
            }
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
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
}
