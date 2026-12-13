use std::fmt;
use std::str::FromStr;

/// Signed units of 0.0001.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(i128);

impl Amount {
    pub const ZERO: Self = Self(0);

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }
}

impl FromStr for Amount {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.is_empty() {
            return Err("missing amount");
        }
        let negative = text.starts_with('-');
        let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        if whole.is_empty() && fraction.is_empty() {
            return Err("invalid decimal");
        }
        let fraction = fraction.trim_end_matches('0');
        if fraction.len() > 4 && fraction.bytes().all(|b| b.is_ascii_digit()) {
            return Err("amount exceeds four places of precision");
        }

        // Accumulate with the sign applied so the magnitude of i128::MIN never has to fit.
        let mut units = 0_i128;
        for byte in whole.bytes().chain(fraction.bytes()) {
            if !byte.is_ascii_digit() {
                return Err("invalid decimal");
            }
            let digit = i128::from(byte - b'0');
            let signed_digit = if negative { -digit } else { digit };
            units = units
                .checked_mul(10)
                .and_then(|n| n.checked_add(signed_digit))
                .ok_or("amount overflow")?;
        }
        for _ in fraction.len()..4 {
            units = units.checked_mul(10).ok_or("amount overflow")?;
        }
        Ok(Self(units))
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 < 0 {
            f.write_str("-")?;
        }
        let units = self.0.unsigned_abs();
        write!(f, "{}.{:04}", units / 10_000, units % 10_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_amounts_round_trip_at_the_lower_limit_and_just_below_zero() {
        for (text, units) in [
            ("-17014118346046923173168730371588410.5728", i128::MIN),
            ("-0.0001", -1),
        ] {
            let amount: Amount = text.parse().unwrap();
            assert_eq!(amount, Amount(units));
            assert_eq!(amount.to_string(), text);
        }
    }

    #[test]
    fn rejects_invalid_signs_and_non_digits() {
        for text in ["+", "-.", "--1", "+-1", "1. 2", "1.000é"] {
            assert!(text.parse::<Amount>().is_err(), "{text}");
        }
    }
}
