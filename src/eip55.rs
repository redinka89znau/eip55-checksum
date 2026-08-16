use crate::keccak::keccak256;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError {
    InvalidLength,
    InvalidHex,
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::InvalidLength => write!(f, "address must contain 40 hex characters"),
            AddressError::InvalidHex => write!(f, "address contains a non-hex character"),
        }
    }
}

impl std::error::Error for AddressError {}

pub fn checksum(address: &str) -> Result<String, AddressError> {
    let raw = address
        .strip_prefix("0x")
        .or_else(|| address.strip_prefix("0X"))
        .unwrap_or(address);
    if raw.len() != 40 {
        return Err(AddressError::InvalidLength);
    }

    let mut lower = [0u8; 40];
    for (index, byte) in raw.bytes().enumerate() {
        let value = hex_value(byte).ok_or(AddressError::InvalidHex)?;
        lower[index] = if value < 10 {
            b'0' + value
        } else {
            b'a' + (value - 10)
        };
    }

    let hash = keccak256(&lower);
    let mut output = String::with_capacity(42);
    output.push_str("0x");
    for (index, byte) in lower.iter().enumerate() {
        let character = *byte as char;
        if character.is_ascii_alphabetic() {
            let nibble = (hash[index / 2] >> (if index % 2 == 0 { 4 } else { 0 })) & 0x0f;
            if nibble >= 8 {
                output.push(character.to_ascii_uppercase());
            } else {
                output.push(character);
            }
        } else {
            output.push(character);
        }
    }
    Ok(output)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
