mod keccak;

use keccak::keccak256;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    InvalidLength { found: usize },
    InvalidHex { index: usize, byte: u8 },
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::Empty => write!(f, "address is empty"),
            AddressError::InvalidLength { found } => {
                write!(f, "address must contain 40 hex characters, found {found}")
            }
            AddressError::InvalidHex { index, byte } => {
                write!(f, "invalid hex byte 0x{byte:02x} at position {index}")
            }
        }
    }
}

impl std::error::Error for AddressError {}

pub fn checksum(address: &str) -> Result<String, AddressError> {
    let lower = normalize(address)?;
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");

    for (index, byte) in lower.bytes().enumerate() {
        if byte.is_ascii_digit() {
            out.push(byte as char);
            continue;
        }
        let nibble = if index % 2 == 0 {
            hash[index / 2] >> 4
        } else {
            hash[index / 2] & 0x0f
        };
        if nibble >= 8 {
            out.push((byte as char).to_ascii_uppercase());
        } else {
            out.push(byte as char);
        }
    }

    Ok(out)
}

fn normalize(address: &str) -> Result<String, AddressError> {
    let trimmed = address.trim();
    if trimmed.is_empty() {
        return Err(AddressError::Empty);
    }

    let raw = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    let bytes = raw.as_bytes();
    if bytes.len() != 40 {
        return Err(AddressError::InvalidLength { found: bytes.len() });
    }

    let mut lower = String::with_capacity(40);
    for (index, &byte) in bytes.iter().enumerate() {
        let normalized = match byte {
            b'0'..=b'9' => byte,
            b'a'..=b'f' => byte,
            b'A'..=b'F' => byte.to_ascii_lowercase(),
            _ => return Err(AddressError::InvalidHex { index, byte }),
        };
        lower.push(normalized as char);
    }

    Ok(lower)
}
