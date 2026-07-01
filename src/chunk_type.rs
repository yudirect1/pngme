#![allow(unused_variables)]

pub use crate::bits::bit_check;
use std::{fmt::Display, str::FromStr};

#[derive(PartialEq, Eq, Debug)]
pub struct ChunkType {
    pub value: [u8; 4],
}

impl ChunkType {
    pub fn bytes(&self) -> [u8; 4] {
        self.value
    }

    fn is_valid(&self) -> bool {
        let value = self.value;

        if !self.is_reserved_bit_valid() {
            return false;
        }

        for number in value.iter() {
            if number < &65 || (number >= &91 && number <= &96) || number > &122 {
                false
            } else {
                continue;
            };
        }

        true
    }

    fn is_critical(&self) -> bool {
        let bytes = self.bytes();

        let first_byte = bytes[0];

        if bit_check::is_bit_set(first_byte, 5) == true {
            false // ancillary
        } else {
            true
        }
    }
    fn is_public(&self) -> bool {
        let bytes = self.bytes();

        let second_byte = bytes[1];

        // if masked 1 is indeed a 1, then return false(chunk type is not public)
        if bit_check::is_bit_set(second_byte, 5) == true {
            false
        } else {
            true
        }
    }
    fn is_reserved_bit_valid(&self) -> bool {
        let bytes = self.bytes();

        let third_byte = bytes[2];

        // if masked 1 is indeed 1 , then return false(chunk type is not reserved)
        if bit_check::is_bit_set(third_byte, 5) == true {
            false
        } else {
            true
        }
    }
    fn is_safe_to_copy(&self) -> bool {
        let bytes = self.bytes();

        let fourth_byte = bytes[3];

        if bit_check::is_bit_set(fourth_byte, 5) == true {
            true
        } else {
            false
        }
    }
}

impl TryFrom<[u8; 4]> for ChunkType {
    type Error = &'static str;
    fn try_from(value: [u8; 4]) -> Result<Self, Self::Error> {
        for number in value.iter() {
            if number < &65 || (number >= &91 && number <= &96) || number > &122 {
                return Err("numbers must be either between 65 and 90 or between 97 and 122");
            }
        }
        Ok(ChunkType { value: value })
    }
}

impl FromStr for ChunkType {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<ChunkType, Self::Err> {
        if !s.as_bytes().iter().all(|b| b.is_ascii_alphabetic()) {
            return Err("The input can only contain a-z and A-Z");
        }

        let bytes: [u8; 4] = s
            .as_bytes()
            .try_into()
            .map_err(|_| "The input must have exactly 4 chars")?;

        Ok(ChunkType { value: bytes })
    }
}

impl Display for ChunkType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", String::from_utf8_lossy(&self.bytes()))
    }
}

#[cfg(test)]
mod chunk_type {
    use super::*;
    use std::convert::TryFrom;
    use std::str::FromStr;

    #[test]
    pub fn test_chunk_type_from_bytes() {
        let expected = [82, 117, 83, 116];
        let actual = ChunkType::try_from([82, 117, 83, 116]).unwrap();

        assert_eq!(expected, actual.bytes());
    }

    #[test]
    pub fn test_chunk_type_from_str() {
        let expected = ChunkType::try_from([82, 117, 83, 116]).unwrap();
        let actual = ChunkType::from_str("RuSt").unwrap();
        assert_eq!(expected, actual);
    }

    #[test]
    pub fn test_chunk_type_is_critical() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_critical());
    }

    #[test]
    pub fn test_chunk_type_is_not_critical() {
        let chunk = ChunkType::from_str("ruSt").unwrap();
        assert!(!chunk.is_critical());
    }

    #[test]
    pub fn test_chunk_type_is_public() {
        let chunk = ChunkType::from_str("RUSt").unwrap();
        assert!(chunk.is_public());
    }

    #[test]
    pub fn test_chunk_type_is_not_public() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(!chunk.is_public());
    }

    #[test]
    pub fn test_chunk_type_is_reserved_bit_valid() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_reserved_bit_valid());
    }

    #[test]
    pub fn test_chunk_type_is_reserved_bit_invalid() {
        let chunk = ChunkType::from_str("Rust").unwrap();
        assert!(!chunk.is_reserved_bit_valid());
    }

    #[test]
    pub fn test_chunk_type_is_safe_to_copy() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_safe_to_copy());
    }

    #[test]
    pub fn test_chunk_type_is_unsafe_to_copy() {
        let chunk = ChunkType::from_str("RuST").unwrap();
        assert!(!chunk.is_safe_to_copy());
    }

    #[test]
    pub fn test_valid_chunk_is_valid() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert!(chunk.is_valid());
    }

    #[test]
    pub fn test_invalid_chunk_is_valid() {
        let chunk = ChunkType::from_str("Rust").unwrap();
        assert!(!chunk.is_valid());

        let chunk = ChunkType::from_str("Ru1t");
        assert!(chunk.is_err());
    }

    #[test]
    pub fn test_chunk_type_string() {
        let chunk = ChunkType::from_str("RuSt").unwrap();
        assert_eq!(&chunk.to_string(), "RuSt");
        // `.to_string()` is a method from `Display` trait and automatically calls custom `fmt()` implementation
    }

    #[test]
    pub fn test_chunk_type_trait_impls() {
        let chunk_type_1: ChunkType = TryFrom::try_from([82, 117, 83, 116]).unwrap();
        let chunk_type_2: ChunkType = FromStr::from_str("RuSt").unwrap();
        let _chunk_string = format!("{}", chunk_type_1);
        let _are_chunks_equal = chunk_type_1 == chunk_type_2;
    }
}
