use rust_decimal::Decimal;
use serde::Deserialize;
use std::{str::FromStr, sync::OnceLock};

const CURRENCY_DATA: &str = include_str!("../currency/iso4217-2026-09-17.json");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Currency {
    code: String,
    minor_unit: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoneyError {
    InvalidCurrency,
    InvalidAmount,
    AmountOutOfRange,
    ExcessPrecision,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Money {
    amount: Decimal,
    currency: Currency,
}

#[derive(Deserialize)]
struct CurrencySnapshot {
    currencies: Vec<CurrencyRecord>,
}

#[derive(Deserialize)]
struct CurrencyRecord {
    code: String,
    minor_unit: u8,
}

fn currencies() -> &'static [CurrencyRecord] {
    static CURRENCIES: OnceLock<Vec<CurrencyRecord>> = OnceLock::new();
    CURRENCIES.get_or_init(|| {
        serde_json::from_str::<CurrencySnapshot>(CURRENCY_DATA)
            .expect("checked-in ISO 4217 snapshot must be valid JSON")
            .currencies
    })
}

impl Currency {
    pub fn parse(code: &str) -> Result<Self, MoneyError> {
        if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(MoneyError::InvalidCurrency);
        }

        let record = currencies()
            .iter()
            .find(|record| record.code == code)
            .ok_or(MoneyError::InvalidCurrency)?;

        Ok(Self {
            code: record.code.clone(),
            minor_unit: record.minor_unit,
        })
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn minor_unit(&self) -> u8 {
        self.minor_unit
    }
}

impl Money {
    pub fn parse(amount: &str, currency: &str) -> Result<Self, MoneyError> {
        let currency = Currency::parse(currency)?;
        let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));

        if whole.is_empty()
            || !whole.bytes().all(|byte| byte.is_ascii_digit())
            || (amount.contains('.')
                && (fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit())))
            || amount.matches('.').count() > 1
            || fraction.len() > 3
        {
            return Err(MoneyError::InvalidAmount);
        }
        if whole.len() > 12 {
            return Err(MoneyError::AmountOutOfRange);
        }

        let value = Decimal::from_str_exact(amount).map_err(|_| MoneyError::InvalidAmount)?;
        if value < Decimal::new(1, 3) || value > Decimal::from_str("999999999999.999").unwrap() {
            return Err(MoneyError::AmountOutOfRange);
        }
        if fraction.len() > usize::from(currency.minor_unit) {
            return Err(MoneyError::ExcessPrecision);
        }

        Ok(Self {
            amount: value,
            currency,
        })
    }

    pub fn amount(&self) -> Decimal {
        self.amount
    }

    pub fn currency(&self) -> &Currency {
        &self.currency
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_amounts_and_currency_precision() {
        assert!(Money::parse("12.34", "USD").is_ok());
        assert!(Money::parse("1", "JPY").is_ok());
        assert!(Money::parse("1.234", "KWD").is_ok());
        assert!(Money::parse("0.001", "KWD").is_ok());
        assert!(Money::parse("999999999999.999", "KWD").is_ok());
    }

    #[test]
    fn rejects_invalid_amounts_and_currency_codes() {
        for amount in [
            "0",
            "0.000",
            "1000000000000",
            "1e2",
            "-1",
            "1.",
            ".1",
            "1.0000",
        ] {
            assert!(Money::parse(amount, "USD").is_err(), "accepted {amount}");
        }
        assert_eq!(Money::parse("1", "usd"), Err(MoneyError::InvalidCurrency));
        assert_eq!(Money::parse("1", "ZZZ"), Err(MoneyError::InvalidCurrency));
    }

    #[test]
    fn reports_values_outside_the_documented_bounds() {
        assert_eq!(Money::parse("0", "USD"), Err(MoneyError::AmountOutOfRange));
        assert_eq!(
            Money::parse("1000000000000", "USD"),
            Err(MoneyError::AmountOutOfRange)
        );
    }

    #[test]
    fn rejects_excess_currency_precision_without_rounding() {
        assert_eq!(
            Money::parse("1.01", "JPY"),
            Err(MoneyError::ExcessPrecision)
        );
        assert_eq!(
            Money::parse("1.234", "USD"),
            Err(MoneyError::ExcessPrecision)
        );
        assert!(Money::parse("1.001", "KWD").is_ok());
    }

    #[test]
    fn supports_iso_codes_added_in_the_snapshot() {
        assert_eq!(Currency::parse("ZWG").unwrap().minor_unit(), 2);
        assert_eq!(Currency::parse("BGN"), Err(MoneyError::InvalidCurrency));
    }
}
