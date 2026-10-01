//! Internet Message Format and MIME helpers.
//!
//! EML files store RFC 5322 Internet messages; MIME adds nested multipart
//! bodies and `message/rfc822` attachments that can themselves contain complete
//! messages. This module keeps parsing intentionally structural: headers,
//! content types, transfer encodings, and decoded attachment bodies.
//!
//! References:
//! - RFC 5322: Internet Message Format
//!   <https://www.rfc-editor.org/rfc/rfc5322>
//! - RFC 2045: MIME Part One, Format of Internet Message Bodies
//!   <https://www.rfc-editor.org/rfc/rfc2045>
//! - RFC 2046: MIME Media Types
//!   <https://www.rfc-editor.org/rfc/rfc2046>
//! - RFC 2183: Content-Disposition
//!   <https://www.rfc-editor.org/rfc/rfc2183>

use std::collections::BTreeMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InternetMessage {
    pub headers: Vec<MailHeader>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub subject: Option<String>,
    pub date: Option<String>,
    pub message_id: Option<String>,
    pub mime_version: Option<String>,
    pub root: MimePart,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MailHeader {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MimePart {
    pub content_type: String,
    pub content_disposition: Option<String>,
    pub filename: Option<String>,
    pub transfer_encoding: Option<String>,
    pub body_size: usize,
    pub body_sha256: String,
    pub decoded_size: Option<usize>,
    pub decoded_sha256: Option<String>,
    pub decoded_data: Option<Vec<u8>>,
    pub external_urls: Vec<String>,
    pub parts: Vec<MimePart>,
}

pub fn looks_like_internet_message(file_name: &str, raw: &[u8]) -> bool {
    let lower_name = file_name.to_ascii_lowercase();
    let extension_matches = lower_name.ends_with(".eml") || lower_name.ends_with(".mht");
    let Some(text) = text_prefix(raw) else {
        return false;
    };
    let Some((header_text, _)) = split_headers_body(&text) else {
        return false;
    };
    let headers = parse_headers(header_text);
    let has_message_header = header_value(&headers, "from").is_some()
        || header_value(&headers, "to").is_some()
        || header_value(&headers, "subject").is_some()
        || header_value(&headers, "date").is_some();
    let has_mime_header = header_value(&headers, "mime-version").is_some()
        || header_value(&headers, "content-type").is_some();
    extension_matches && has_message_header || has_message_header && has_mime_header
}

pub fn analyze_internet_message(raw: &[u8]) -> Option<InternetMessage> {
    let text = text_prefix(raw)?;
    let (header_text, body_text) = split_headers_body(&text)?;
    let headers = parse_headers(header_text);
    if headers.is_empty() {
        return None;
    }
    let root = parse_mime_part(&headers, body_text.as_bytes());
    Some(InternetMessage {
        from: header_value(&headers, "from"),
        to: header_value(&headers, "to"),
        subject: header_value(&headers, "subject"),
        date: header_value(&headers, "date"),
        message_id: header_value(&headers, "message-id"),
        mime_version: header_value(&headers, "mime-version"),
        headers,
        root,
    })
}

fn parse_mime_part(headers: &[MailHeader], body: &[u8]) -> MimePart {
    let content_type =
        header_value(headers, "content-type").unwrap_or_else(|| "text/plain".to_string());
    let content_disposition = header_value(headers, "content-disposition");
    let transfer_encoding = header_value(headers, "content-transfer-encoding");
    let filename = filename_from_headers(headers);
    let decoded = decode_body(body, transfer_encoding.as_deref());
    let parts = content_type_parameter(&content_type, "boundary")
        .filter(|_| {
            content_type_type(&content_type)
                .to_ascii_lowercase()
                .starts_with("multipart/")
        })
        .map(|boundary| split_multipart_body(body, &boundary))
        .unwrap_or_default();
    let external_urls = if parts.is_empty() {
        extract_external_urls(decoded.as_deref().unwrap_or(body))
    } else {
        Vec::new()
    };
    MimePart {
        content_type: content_type.clone(),
        content_disposition,
        filename,
        transfer_encoding,
        body_size: body.len(),
        body_sha256: sha256_hex(body),
        decoded_size: decoded.as_ref().map(Vec::len),
        decoded_sha256: decoded.as_deref().map(sha256_hex),
        decoded_data: decoded,
        external_urls,
        parts,
    }
}

fn split_multipart_body(body: &[u8], boundary: &str) -> Vec<MimePart> {
    let text = String::from_utf8_lossy(body);
    let marker = format!("--{boundary}");
    let closing_marker = format!("--{boundary}--");
    let mut parts = Vec::new();
    let mut current = Vec::new();
    let mut in_part = false;
    for line in text.lines() {
        let trimmed = line.trim_end_matches('\r');
        if trimmed == marker || trimmed == closing_marker {
            if in_part && !current.is_empty() {
                if let Some(part) = parse_raw_part(&current.join("\r\n")) {
                    parts.push(part);
                }
                current.clear();
            }
            if trimmed == closing_marker {
                break;
            }
            in_part = true;
        } else if in_part {
            current.push(line);
        }
    }
    parts
}

fn parse_raw_part(text: &str) -> Option<MimePart> {
    let (headers, body) = split_headers_body(text)?;
    let headers = parse_headers(headers);
    Some(parse_mime_part(&headers, body.as_bytes()))
}

fn parse_headers(text: &str) -> Vec<MailHeader> {
    let mut unfolded: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = unfolded.last_mut() {
                last.push(' ');
                last.push_str(line.trim());
            }
        } else {
            unfolded.push(line.to_string());
        }
    }
    unfolded
        .into_iter()
        .filter_map(|line| {
            let (name, value) = line.split_once(':')?;
            Some(MailHeader {
                name: name.trim().to_string(),
                value: value.trim().to_string(),
            })
        })
        .collect()
}

fn header_value(headers: &[MailHeader], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|header| header.name.eq_ignore_ascii_case(name))
        .map(|header| header.value.clone())
}

fn filename_from_headers(headers: &[MailHeader]) -> Option<String> {
    header_value(headers, "content-disposition")
        .and_then(|value| content_type_parameter(&value, "filename"))
        .or_else(|| {
            header_value(headers, "content-type")
                .and_then(|value| content_type_parameter(&value, "name"))
        })
}

fn content_type_type(value: &str) -> String {
    value.split(';').next().unwrap_or(value).trim().to_string()
}

fn content_type_parameter(value: &str, wanted: &str) -> Option<String> {
    let parameters = value
        .split(';')
        .skip(1)
        .filter_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            let value = value.trim().trim_matches('"').to_string();
            Some((key.trim().to_ascii_lowercase(), value))
        })
        .collect::<BTreeMap<_, _>>();
    parameters.get(&wanted.to_ascii_lowercase()).cloned()
}

fn decode_body(body: &[u8], encoding: Option<&str>) -> Option<Vec<u8>> {
    match encoding.unwrap_or("").trim().to_ascii_lowercase().as_str() {
        "base64" => {
            let compact = body
                .iter()
                .copied()
                .filter(|byte| !byte.is_ascii_whitespace())
                .collect::<Vec<_>>();
            STANDARD.decode(compact).ok()
        }
        "quoted-printable" => Some(decode_quoted_printable(body)),
        _ => None,
    }
}

fn decode_quoted_printable(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut index = 0usize;
    while index < body.len() {
        if body[index] == b'=' {
            if matches!(body.get(index + 1), Some(b'\r'))
                && matches!(body.get(index + 2), Some(b'\n'))
            {
                index += 3;
                continue;
            }
            if let Some(slice) = body.get(index + 1..index + 3)
                && let [hi, lo] = slice
                && let (Some(hi), Some(lo)) = (hex_nibble(*hi), hex_nibble(*lo))
            {
                out.push((hi << 4) | lo);
                index += 3;
                continue;
            }
        }
        out.push(body[index]);
        index += 1;
    }
    out
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn extract_external_urls(data: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(data);
    let mut urls = Vec::new();
    for marker in ["http://", "https://"] {
        let lower = text.to_ascii_lowercase();
        let mut offset = 0usize;
        while let Some(index) = lower[offset..].find(marker) {
            let start = offset + index;
            let tail = &text[start..];
            let end = tail
                .find(|ch: char| {
                    ch.is_ascii_whitespace()
                        || matches!(ch, '"' | '\'' | '<' | '>' | ')' | ']' | '}')
                })
                .unwrap_or(tail.len());
            let url = tail[..end].trim_end_matches(['.', ',', ';']).to_string();
            if !urls.contains(&url) {
                urls.push(url);
            }
            offset = start + end;
        }
    }
    urls
}

fn split_headers_body(text: &str) -> Option<(&str, &str)> {
    text.split_once("\r\n\r\n")
        .or_else(|| text.split_once("\n\n"))
}

fn text_prefix(raw: &[u8]) -> Option<String> {
    let sample = raw.get(..raw.len().min(1024 * 1024))?;
    if sample.contains(&0) {
        return None;
    }
    Some(String::from_utf8_lossy(sample).into_owned())
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multipart_attachment() {
        let raw = b"From: a@example.test\r\nTo: b@example.test\r\nSubject: hi\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nhello\r\n--b\r\nContent-Type: application/octet-stream; name=\"payload.bin\"\r\nContent-Disposition: attachment; filename=\"payload.bin\"\r\nContent-Transfer-Encoding: base64\r\n\r\nUAAAAA==\r\n--b--\r\n";
        let message = analyze_internet_message(raw).expect("message");
        assert_eq!(message.subject.as_deref(), Some("hi"));
        assert_eq!(message.root.parts.len(), 2);
        assert_eq!(
            message.root.parts[1].filename.as_deref(),
            Some("payload.bin")
        );
        assert_eq!(message.root.parts[1].decoded_size, Some(4));
    }
}
