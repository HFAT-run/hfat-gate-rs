//! The element types of the array rows that Gate writes as text where the number would do.
//!
//! Gate writes the time and the amounts of a spot candlestick row as strings, for example
//! `"1793190102"` and `"0.0004"`. Each element type takes the string and the bare number, so a
//! release of Gate that adds or drops the quotes does not fail an answer. A field of an answer
//! object reads through the `hfat_core::lenient` readers directly.

use hfat_core::lenient::{decimal_from_str_or_number, whole_number_from_str_or_number};
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer};

/// A decimal that Gate writes as text, read exactly.
pub(crate) struct Amount(pub(crate) Decimal);

impl<'de> Deserialize<'de> for Amount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        decimal_from_str_or_number(deserializer).map(Self)
    }
}

/// A whole number that Gate writes as text, for example a time in seconds.
pub(crate) struct Count(pub(crate) u64);

impl<'de> Deserialize<'de> for Count {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        whole_number_from_str_or_number(deserializer).map(Self)
    }
}
