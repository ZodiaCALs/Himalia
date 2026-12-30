//! RFC 3501 §5.1.3 Modified UTF-7 codec.

use std::fmt;

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharsetError { pub message: String }
impl fmt::Display for CharsetError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "CharsetError: {}", self.message) } }
impl std::error::Error for CharsetError {}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b',' => Some(63),
        _ => None,
    }
}

pub fn decode_modified_utf7(input: &str) -> Result<String, CharsetError> {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'&' { out.push(bytes[i] as char); i += 1; continue; }
        i += 1;
        if i >= bytes.len() { return Err(CharsetError { message: "unterminated '&'".into() }); }
        if bytes[i] == b'-' { out.push('&'); i += 1; continue; }
        let start = i;
        while i < bytes.len() && bytes[i] != b'-' { i += 1; }
        if i >= bytes.len() { return Err(CharsetError { message: "unterminated sequence".into() }); }
        let b64 = &bytes[start..i];
        i += 1;
        let (mut buf, mut bits) = (0u32, 0u8);
        let mut raw = Vec::with_capacity(b64.len());
        for &ch in b64 {
            let v = b64_val(ch).ok_or_else(|| CharsetError { message: format!("invalid byte: {ch}") })?;
            buf = (buf << 6) | (v as u32);
            bits += 6;
            if bits >= 8 { bits -= 8; raw.push(((buf >> bits) & 0xFF) as u8); }
        }
        if raw.len() % 2 != 0 { return Err(CharsetError { message: "odd UTF-16BE length".into() }); }
        let utf16: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        out.push_str(&String::from_utf16(&utf16).map_err(|_| CharsetError { message: "invalid UTF-16BE".into() })?);
    }
    Ok(out)
}

pub fn encode_modified_utf7(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut non_ascii: Vec<u16> = Vec::new();
    let flush = |out: &mut String, non_ascii: &mut Vec<u16>| {
        if non_ascii.is_empty() { return; }
        out.push('&');
        let (mut buf, mut bits) = (0u32, 0u8);
        for unit in non_ascii.drain(..) {
            for byte in unit.to_be_bytes() {
                buf = (buf << 8) | (byte as u32);
                bits += 8;
                while bits >= 6 { bits -= 6; out.push(B64_ALPHABET[((buf >> bits) & 0x3F) as usize] as char); }
            }
        }
        if bits > 0 { out.push(B64_ALPHABET[((buf << (6 - bits)) & 0x3F) as usize] as char); }
        out.push('-');
    };
    for ch in input.chars() {
        let code = ch as u32;
        if (0x20..=0x7E).contains(&code) {
            flush(&mut out, &mut non_ascii);
            if ch == '&' { out.push_str("&-"); } else { out.push(ch); }
        } else {
            let mut u16_buf = [0u16; 2];
            for u in ch.encode_utf16(&mut u16_buf) { non_ascii.push(*u); }
        }
    }
    flush(&mut out, &mut non_ascii);
    out
}

pub fn decode_text_safe(bytes: &[u8], _declared_charset: &str) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
