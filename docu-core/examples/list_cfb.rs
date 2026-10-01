use std::env;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use docu_core::vba::decompress_vba_stream;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mut all_preview = false;
    let path = loop {
        match args.next().as_deref() {
            Some("--all-preview") => all_preview = true,
            Some(path) => break path.to_string(),
            None => return Err("usage: list_cfb [--all-preview] <file>".into()),
        }
    };
    let mut compound = cfb::CompoundFile::open(File::open(path)?)?;
    for entry in compound.walk().collect::<Vec<_>>() {
        let path = entry.path().to_string_lossy().replace('\\', "/");
        if entry.is_stream() {
            let mut bytes = Vec::new();
            compound
                .open_stream(Path::new(&path))?
                .read_to_end(&mut bytes)?;
            println!("{path} stream {} bytes", bytes.len());
            let ascii = interesting_ascii_strings(&bytes);
            let utf16 = interesting_utf16le_strings(&bytes);
            if all_preview || !ascii.is_empty() || !utf16.is_empty() {
                println!("  hex: {}", hex_preview(&bytes, 128));
                println!("  ascii: {}", ascii_preview(&bytes, 128));
                if bytes.first().copied() == Some(0x01) {
                    match decompress_vba_stream(&bytes) {
                        Ok(source) => {
                            println!("  vba-source-bytes: {}", source.len());
                            println!("  vba-source-preview: {}", ascii_preview(&source, 256));
                        }
                        Err(error) => println!("  vba-source-error: {error}"),
                    }
                }
                for string in ascii {
                    println!("  ascii-string: {string}");
                }
                for string in utf16 {
                    println!("  utf16-string: {string}");
                }
            }
        } else {
            println!("{path} storage");
        }
    }
    Ok(())
}

fn interesting_ascii_strings(bytes: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = Vec::new();
    for byte in bytes {
        if matches!(byte, 0x20..=0x7e) {
            current.push(*byte);
        } else {
            push_ascii_string(&mut strings, &mut current);
        }
    }
    push_ascii_string(&mut strings, &mut current);
    strings
}

fn push_ascii_string(strings: &mut Vec<String>, current: &mut Vec<u8>) {
    if current.len() >= 6 {
        let value = String::from_utf8_lossy(current).to_string();
        if looks_interesting(&value) {
            strings.push(value);
        }
    }
    current.clear();
}

fn interesting_utf16le_strings(bytes: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    for parity in 0..2 {
        let mut current = Vec::new();
        let mut pos = parity;
        while pos + 1 < bytes.len() {
            let value = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
            let ch = char::from_u32(value as u32).unwrap_or('\0');
            if matches!(ch, '\u{20}'..='\u{7e}') {
                current.push(ch);
            } else {
                push_utf16_string(&mut strings, &mut current);
            }
            pos += 2;
        }
        push_utf16_string(&mut strings, &mut current);
    }
    strings
}

fn push_utf16_string(strings: &mut Vec<String>, current: &mut Vec<char>) {
    if current.len() >= 6 {
        let value = current.iter().collect::<String>();
        if looks_interesting(&value) {
            strings.push(value);
        }
    }
    current.clear();
}

fn looks_interesting(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("new:")
        || lower.contains("powershell")
        || lower.contains("cmd")
        || lower.contains("http")
        || lower.contains(".exe")
        || lower.contains("frombase64")
        || (value.len() > 24
            && value
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "+/=".contains(ch)))
}

fn hex_preview(bytes: &[u8], max: usize) -> String {
    bytes
        .iter()
        .take(max)
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn ascii_preview(bytes: &[u8], max: usize) -> String {
    bytes
        .iter()
        .take(max)
        .map(|byte| match byte {
            0x20..=0x7e => char::from(*byte),
            _ => '.',
        })
        .collect()
}
