use url::Url;

use super::validation::sanitize_filename;

pub fn parse_content_range_total(header_val: &str) -> Option<u64> {
    let (_, total_part) = header_val.trim().split_once('/')?;
    let total_str = total_part.trim();
    if total_str == "*" {
        None
    } else {
        total_str.parse::<u64>().ok()
    }
}

pub fn parse_content_disposition_filename(header_val: &str) -> Option<String> {
    let mut plain_name: Option<String> = None;
    for part in header_val.split(';') {
        let trimmed = part.trim();
        let lower = trimmed.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("filename*=") {
            let original_rest = &trimmed[trimmed.len() - rest.len()..];
            let value = original_rest.trim().trim_matches('"');
            let encoded = value
                .splitn(3, '\'')
                .nth(2)
                .unwrap_or(value);
            if let Some(decoded) = percent_decode(encoded) {
                let candidate = sanitize_filename(&decoded);
                if candidate != "download" {
                    return Some(candidate);
                }
            }
        } else if let Some(rest) = lower.strip_prefix("filename=") {
            let original_rest = &trimmed[trimmed.len() - rest.len()..];
            let unquoted = original_rest.trim().trim_matches('"').trim_matches('\'');
            if !unquoted.is_empty() {
                plain_name = Some(sanitize_filename(unquoted));
            }
        }
    }
    plain_name
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex_str = std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?;
            let val = u8::from_str_radix(hex_str, 16).ok()?;
            out.push(val);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn filename_from_url(url: &Url) -> Option<String> {
    let segments = url.path_segments()?;
    let last = segments.filter(|s| !s.is_empty()).next_back()?;
    let decoded = percent_decode(last).unwrap_or_else(|| last.to_string());
    let cleaned = sanitize_filename(&decoded);
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_content_disposition_and_range_headers() {
        assert_eq!(
            parse_content_disposition_filename("attachment; filename=\"setup.zip\""),
            Some("setup.zip".to_string())
        );
        assert_eq!(
            parse_content_disposition_filename("attachment; filename*=UTF-8''my%20archive.tar.gz"),
            Some("my archive.tar.gz".to_string())
        );
        assert_eq!(
            parse_content_range_total("bytes 0-0/48200123"),
            Some(48_200_123)
        );
        assert_eq!(parse_content_range_total("bytes 0-0/*"), None);
    }
}
