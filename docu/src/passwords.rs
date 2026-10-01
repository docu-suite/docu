use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

pub(crate) fn password_for_bytes<'a>(
    passwords: &'a BTreeMap<String, String>,
    bytes: &[u8],
) -> Option<&'a str> {
    let sha256 = sha256_hex(bytes);
    passwords.get(&sha256).map(String::as_str)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}
