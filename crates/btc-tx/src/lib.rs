#![no_std]
#![forbid(unsafe_code)]

//! Read a Bitcoin transaction in witness-stripped wire format (design §4.2).

use core::fmt;
use sha2::{Digest, Sha256};

/// A structurally checked transaction borrowing the bytes committed to by its txid.
#[derive(Debug)]
pub struct StrippedTransaction<'a> {
    bytes: &'a [u8],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    MerkleNodeLength,
    /// The parser read zero in the input-count position. Full SegWit serialization
    /// puts its `0x00` marker here. Pass witness-stripped bytes to [`StrippedTransaction::parse`].
    MissingInputs,
    MissingOutputs,
    NonMinimalCompactSize,
    Truncated,
    TrailingBytes,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MerkleNodeLength => "a 64-byte transaction has the length of a Merkle inner node",
            Self::MissingInputs => "expected a nonzero input count in witness-stripped encoding",
            Self::MissingOutputs => "expected at least one transaction output",
            Self::NonMinimalCompactSize => "non-minimal CompactSize encoding",
            Self::Truncated => "incomplete transaction field",
            Self::TrailingBytes => "unexpected bytes after locktime",
        })
    }
}

impl core::error::Error for ParseError {}

impl<'a> StrippedTransaction<'a> {
    /// Consume one complete transaction in base serialization, including locktime.
    /// The kit rejects exactly 64 bytes before the transaction can be used as an SPV leaf.
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ParseError> {
        if bytes.len() == 64 {
            return Err(ParseError::MerkleNodeLength);
        }

        let mut rest = bytes;
        advance(&mut rest, 4)?; // version
        let inputs = compact_size(&mut rest)?;
        if inputs == 0 {
            return Err(ParseError::MissingInputs);
        }
        for _ in 0..inputs {
            advance(&mut rest, 36)?; // previous txid and output index
            skip_script(&mut rest)?;
            advance(&mut rest, 4)?; // sequence
        }

        let outputs = compact_size(&mut rest)?;
        if outputs == 0 {
            return Err(ParseError::MissingOutputs);
        }
        for _ in 0..outputs {
            advance(&mut rest, 8)?; // value in satoshis
            skip_script(&mut rest)?;
        }
        advance(&mut rest, 4)?; // locktime
        if !rest.is_empty() {
            return Err(ParseError::TrailingBytes);
        }
        Ok(Self { bytes })
    }

    /// SHA256d in the byte order used by Bitcoin outpoints and Merkle leaves.
    /// Reverse the digest to obtain the usual explorer hex representation.
    pub fn txid(&self) -> [u8; 32] {
        Sha256::digest(Sha256::digest(self.bytes)).into()
    }
}

fn advance(bytes: &mut &[u8], len: usize) -> Result<(), ParseError> {
    *bytes = bytes.get(len..).ok_or(ParseError::Truncated)?;
    Ok(())
}

fn skip_script(bytes: &mut &[u8]) -> Result<(), ParseError> {
    let len = compact_size(bytes)?;
    advance(bytes, len)
}

fn read<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N], ParseError> {
    let (field, rest) = bytes
        .split_first_chunk::<N>()
        .ok_or(ParseError::Truncated)?;
    *bytes = rest;
    Ok(*field)
}

fn compact_size(bytes: &mut &[u8]) -> Result<usize, ParseError> {
    let (value, minimum) = match read::<1>(bytes)?[0] {
        0xfd => (u64::from(u16::from_le_bytes(read(bytes)?)), 0xfd),
        0xfe => (u64::from(u32::from_le_bytes(read(bytes)?)), 0x1_0000),
        0xff => (u64::from_le_bytes(read(bytes)?), 0x1_0000_0000),
        small => return Ok(usize::from(small)),
    };
    if value < minimum {
        return Err(ParseError::NonMinimalCompactSize);
    }
    // Every counted item consumes bytes. A value larger than usize cannot fit in this slice.
    usize::try_from(value).map_err(|_| ParseError::Truncated)
}
