//! Size literal parsing and unit conversion.
//!
//! A literal is a decimal magnitude followed by an optional suffix, for
//! example `10MiB`, `1.5 GB`, `4096` or `2_tb`. Suffixes are resolved
//! through a `HashMap` index rebuilt per call, which keeps the table
//! small enough to audit and avoids global mutable state.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// Binary suffixes, powers of 1024.
pub const BINARY_UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

/// Decimal suffixes, powers of 1000. `B` is shared with the binary family.
pub const DECIMAL_UNITS: [&str; 5] = ["KB", "MB", "GB", "TB", "PB"];

/// Build the suffix index: canonical name to byte multiplier.
pub fn unit_index() -> HashMap<&'static str, u128> {
    let mut index = HashMap::new();
    index.insert("B", 1u128);
    for (power, name) in BINARY_UNITS.iter().enumerate().skip(1) {
        index.insert(*name, 1024u128.pow(power as u32));
    }
    for (power, name) in DECIMAL_UNITS.iter().enumerate() {
        index.insert(*name, 1000u128.pow(power as u32 + 1));
    }
    index.insert("K", 1_000);
    index.insert("M", 1_000_000);
    index.insert("G", 1_000_000_000);
    index
}

/// Failure modes for literal parsing and unit lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// The literal was empty or only whitespace.
    Empty,
    /// A leading minus sign was supplied.
    Negative,
    /// The magnitude could not be read as a number.
    InvalidNumber(String),
    /// The suffix is absent from the index.
    UnknownUnit(String),
    /// The result does not fit in the u128 byte range.
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "empty size literal"),
            ParseError::Negative => write!(f, "size literals must not be negative"),
            ParseError::InvalidNumber(raw) => write!(f, "invalid magnitude: {}", raw),
            ParseError::UnknownUnit(raw) => write!(f, "unknown unit suffix: {}", raw),
            ParseError::Overflow => write!(f, "magnitude exceeds the u128 byte range"),
        }
    }
}

impl Error for ParseError {}

/// A byte count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Size {
    bytes: u128,
}

impl Size {
    /// Wrap a raw byte count.
    pub fn from_bytes(bytes: u128) -> Self {
        Size { bytes }
    }

    /// Raw byte count.
    pub fn bytes(&self) -> u128 {
        self.bytes
    }

    /// Express the size in `unit`, returning a fractional count.
    pub fn as_unit(&self, unit: &str) -> Result<f64, ParseError> {
        let multiplier = lookup_unit(unit)?;
        Ok(self.bytes as f64 / multiplier as f64)
    }

    /// Render with the largest binary suffix that keeps the value at or above one.
    pub fn best_binary(&self) -> String {
        let index = unit_index();
        let mut chosen = ("B", 1u128);
        for name in BINARY_UNITS.iter() {
            let multiplier = index.get(*name).copied().unwrap_or(1);
            if self.bytes >= multiplier {
                chosen = (*name, multiplier);
            }
        }
        let (name, multiplier) = chosen;
        if multiplier == 1 {
            format!("{} {}", self.bytes, name)
        } else {
            format!("{:.2} {}", self.bytes as f64 / multiplier as f64, name)
        }
    }
}

/// Resolve a suffix to its multiplier, accepting any letter case.
pub fn lookup_unit(raw: &str) -> Result<u128, ParseError> {
    let index = unit_index();
    if let Some(multiplier) = index.get(raw) {
        return Ok(*multiplier);
    }
    let folded = index
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(raw))
        .map(|(_, multiplier)| *multiplier);
    folded.ok_or_else(|| ParseError::UnknownUnit(raw.to_string()))
}

/// Parse a size literal such as `10MiB` or `1.5 GB`.
pub fn parse(input: &str) -> Result<Size, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }
    if trimmed.starts_with('-') {
        return Err(ParseError::Negative);
    }
    let split = trimmed
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '_'))
        .unwrap_or(trimmed.len());
    let (number, suffix) = trimmed.split_at(split);
    if number.is_empty() {
        return Err(ParseError::InvalidNumber(trimmed.to_string()));
    }
    let cleaned = number.replace('_', "");
    let magnitude: f64 = cleaned
        .parse()
        .map_err(|_| ParseError::InvalidNumber(number.to_string()))?;
    let suffix = suffix.trim();
    let multiplier = if suffix.is_empty() {
        1
    } else {
        lookup_unit(suffix)?
    };
    let bytes = magnitude * multiplier as f64;
    if !bytes.is_finite() || bytes < 0.0 || bytes > u128::MAX as f64 {
        return Err(ParseError::Overflow);
    }
    Ok(Size::from_bytes(bytes.round() as u128))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_covers_both_families() {
        let index = unit_index();
        assert_eq!(index.get("MiB").copied(), Some(1_048_576u128));
        assert_eq!(index.get("MB").copied(), Some(1_000_000u128));
        assert_eq!(index.get("B").copied(), Some(1u128));
    }

    #[test]
    fn best_binary_picks_largest_fitting_suffix() {
        let size = parse("1536MiB").unwrap();
        assert_eq!(size.best_binary(), "1.50 GiB");
        assert_eq!(Size::from_bytes(512).best_binary(), "512 B");
    }
}
