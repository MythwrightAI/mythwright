//! The protobuf wire format read from untrusted bytes: each field of a
//! message by its number and wire type, held to the rules of `lib.rs`.
//! Every length is checked against the bytes left, a varint is at most ten
//! bytes, a field number is within protobuf's range, and a field this
//! reader is not asked for is passed over by its wire type. The start and
//! end of a group (wire types 3 and 4) and the wire types 6 and 7, which
//! no OTLP message uses, are malformed: a group is passed over only by
//! reading into it, which is where a reader's stack is spent.
//!
//! Nothing here goes deeper than the message it is reading: a message in a
//! field is handed back as its bytes, for its own reader.

use crate::Refused;

/// What a field holds, by its wire type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field<'a> {
    Varint(u64),
    Fixed64(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
}

/// The fields of one message, read one at a time.
pub struct Fields<'a> {
    bytes: &'a [u8],
    at: usize,
}

/// The largest field number protobuf allows (`2^29 - 1`).
const MOST_FIELD: u64 = (1 << 29) - 1;

impl<'a> Fields<'a> {
    pub fn of(bytes: &'a [u8]) -> Self {
        Fields { bytes, at: 0 }
    }

    /// The next field and its number, none at the end; malformed where the bytes do not hold one whole.
    pub fn next_field(&mut self) -> Result<Option<(u32, Field<'a>)>, Refused> {
        if self.at == self.bytes.len() {
            return Ok(None);
        }
        let tag = self.varint()?;
        let number = tag >> 3;
        if number == 0 || number > MOST_FIELD {
            return Err(Refused::malformed(format!(
                "a field numbered {number}, which protobuf does not allow"
            )));
        }
        // Within the range just checked, so it fits.
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        let field = match tag & 7 {
            0 => Field::Varint(self.varint()?),
            1 => Field::Fixed64(u64::from_le_bytes(self.take(8)?.try_into().unwrap_or([0; 8]))),
            2 => {
                let length = self.varint()?;
                let length = usize::try_from(length).unwrap_or(usize::MAX);
                Field::Bytes(self.take(length)?)
            }
            5 => Field::Fixed32(u32::from_le_bytes(self.take(4)?.try_into().unwrap_or([0; 4]))),
            3 | 4 => {
                return Err(Refused::malformed(format!(
                    "field {number} is a group (wire type {}), which no OTLP message has",
                    tag & 7
                )));
            }
            other => {
                return Err(Refused::malformed(format!(
                    "field {number} has the wire type {other}, which there is not"
                )));
            }
        };
        Ok(Some((number, field)))
    }

    /// A varint of at most ten bytes, whose tenth holds no more than the one bit a `u64` has left.
    fn varint(&mut self) -> Result<u64, Refused> {
        let mut value: u64 = 0;
        for nth in 0..10 {
            let Some(&byte) = self.bytes.get(self.at) else {
                return Err(Refused::malformed("a number runs past the end of the body"));
            };
            self.at += 1;
            // The tenth byte holds the one bit a `u64` has left, and ends the number.
            if nth == 9 && byte > 1 {
                return Err(Refused::malformed("a number runs on past ten bytes, or past 64 bits"));
            }
            value |= u64::from(byte & 0x7f) << (7 * nth);
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Ok(value)
    }

    /// The next `length` bytes, where there are that many left.
    fn take(&mut self, length: usize) -> Result<&'a [u8], Refused> {
        let left = self.bytes.len() - self.at;
        if length > left {
            return Err(Refused::malformed(format!(
                "a field says it is {length} bytes long, and {left} are left"
            )));
        }
        let taken = &self.bytes[self.at..self.at + length];
        self.at += length;
        Ok(taken)
    }
}

impl<'a> Field<'a> {
    /// What a field of a varint type holds; malformed for any other wire type.
    pub fn varint(self, what: &str) -> Result<u64, Refused> {
        match self {
            Field::Varint(value) => Ok(value),
            _ => Err(wrong(what)),
        }
    }

    pub fn fixed64(self, what: &str) -> Result<u64, Refused> {
        match self {
            Field::Fixed64(value) => Ok(value),
            _ => Err(wrong(what)),
        }
    }

    pub fn double(self, what: &str) -> Result<f64, Refused> {
        self.fixed64(what).map(f64::from_bits)
    }

    pub fn bytes(self, what: &str) -> Result<&'a [u8], Refused> {
        match self {
            Field::Bytes(bytes) => Ok(bytes),
            _ => Err(wrong(what)),
        }
    }

    /// A string: invalid UTF-8 is replaced by U+FFFD, as decoders should (spec, *UTF-8 String Handling*).
    pub fn text(self, what: &str) -> Result<String, Refused> {
        self.bytes(what).map(|bytes| String::from_utf8_lossy(bytes).into_owned())
    }
}

fn wrong(what: &str) -> Refused {
    Refused::malformed(format!("`{what}` is sent with a wire type it does not have"))
}
