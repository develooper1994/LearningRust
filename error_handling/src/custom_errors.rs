//! Custom error types using std::error::Error and std::fmt::Display.

use std::fmt;
use std::num::ParseIntError;

// ── Custom error enum ──────────────────────────────────────────────────────────

/// Domain-specific errors for a simple calculator.
#[derive(Debug, PartialEq)]
pub enum CalcError {
    /// Input string could not be parsed as an integer.
    ParseError(ParseIntError),
    /// Attempted to divide by zero.
    DivisionByZero,
    /// Result would overflow.
    Overflow,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::ParseError(e) => write!(f, "parse error: {e}"),
            CalcError::DivisionByZero => write!(f, "division by zero"),
            CalcError::Overflow => write!(f, "arithmetic overflow"),
        }
    }
}

impl std::error::Error for CalcError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CalcError::ParseError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for CalcError {
    fn from(e: ParseIntError) -> Self {
        CalcError::ParseError(e)
    }
}

// ── Calculator using ? operator ────────────────────────────────────────────────

/// Parses and divides two numeric strings.
pub fn divide_strings(a: &str, b: &str) -> Result<i32, CalcError> {
    let x: i32 = a.trim().parse()?; // ParseIntError auto-converts via From
    let y: i32 = b.trim().parse()?;
    if y == 0 {
        return Err(CalcError::DivisionByZero);
    }
    Ok(x / y)
}

/// Multiplies two i32 values, returning `CalcError::Overflow` on overflow.
pub fn safe_multiply(a: i32, b: i32) -> Result<i32, CalcError> {
    a.checked_mul(b).ok_or(CalcError::Overflow)
}

// ── Entry point ────────────────────────────────────────────────────────────────

pub fn run() {
    let cases: &[(&str, &str)] = &[
        ("10", "2"),
        ("10", "0"),
        ("abc", "2"),
        ("10", "xyz"),
    ];

    for (a, b) in cases {
        match divide_strings(a, b) {
            Ok(result) => println!("{a} / {b} = {result}"),
            Err(e) => println!("Error dividing {a}/{b}: {e}"),
        }
    }

    match safe_multiply(i32::MAX, 2) {
        Ok(v) => println!("Product = {v}"),
        Err(e) => println!("Overflow error: {e}"),
    }

    match safe_multiply(6, 7) {
        Ok(v) => println!("6 * 7 = {v}"),
        Err(e) => println!("Error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divide_ok() {
        assert_eq!(divide_strings("10", "2"), Ok(5));
    }

    #[test]
    fn divide_by_zero() {
        assert_eq!(divide_strings("5", "0"), Err(CalcError::DivisionByZero));
    }

    #[test]
    fn divide_parse_error_a() {
        assert!(matches!(
            divide_strings("bad", "2"),
            Err(CalcError::ParseError(_))
        ));
    }

    #[test]
    fn divide_parse_error_b() {
        assert!(matches!(
            divide_strings("2", "bad"),
            Err(CalcError::ParseError(_))
        ));
    }

    #[test]
    fn safe_multiply_ok() {
        assert_eq!(safe_multiply(6, 7), Ok(42));
    }

    #[test]
    fn safe_multiply_overflow() {
        assert_eq!(safe_multiply(i32::MAX, 2), Err(CalcError::Overflow));
    }

    #[test]
    fn error_display_division_by_zero() {
        let e = CalcError::DivisionByZero;
        assert_eq!(e.to_string(), "division by zero");
    }

    #[test]
    fn error_display_overflow() {
        assert_eq!(CalcError::Overflow.to_string(), "arithmetic overflow");
    }
}
