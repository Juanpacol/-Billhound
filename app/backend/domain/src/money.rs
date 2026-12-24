use std::fmt;

/// Three-letter currency code, in upper case.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Currency(String);

impl Currency {
    /// Returns `None` unless the text is exactly three letters.
    pub fn new(raw: &str) -> Option<Self> {
        let code = raw.trim();
        (code.len() == 3 && code.chars().all(|c| c.is_ascii_alphabetic()))
            .then(|| Self(code.to_ascii_uppercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An amount in hundredths, so 12.34 is 1234.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Money {
    pub minor_units: i64,
    pub currency: Currency,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn currency_is_trimmed_and_upper_case() {
        assert_eq!(Currency::new(" eur ").unwrap().as_str(), "EUR");
    }

    #[test]
    fn currency_needs_exactly_three_letters() {
        for raw in ["", "EU", "EURO", "E1R", "€"] {
            assert_eq!(Currency::new(raw), None, "{raw}");
        }
    }
}
