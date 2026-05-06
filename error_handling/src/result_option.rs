//! Result<T,E>, Option<T>, and the ? operator.

use std::num::ParseIntError;

// ── Parsing helpers ────────────────────────────────────────────────────────────

/// Parses a string to `i32`, returning a `ParseIntError` on failure.
pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.trim().parse::<i32>()
}

/// Doubles a parsed integer; propagates errors with `?`.
pub fn double_number(s: &str) -> Result<i32, ParseIntError> {
    let n = parse_number(s)?;
    Ok(n * 2)
}

/// Adds two numeric strings.  Returns `Err` if either cannot be parsed.
pub fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.trim().parse::<i32>()?;
    let y = b.trim().parse::<i32>()?;
    Ok(x + y)
}

// ── Option helpers ─────────────────────────────────────────────────────────────

/// Returns the first element of a slice, or `None`.
pub fn first<T>(slice: &[T]) -> Option<&T> {
    slice.first()
}

/// Returns the index of the first even number, or `None`.
pub fn first_even(numbers: &[i32]) -> Option<usize> {
    numbers.iter().position(|&n| n % 2 == 0)
}

/// Chains Option operations: parse → double → add 1.
pub fn option_chain(s: &str) -> Option<i32> {
    s.trim()
        .parse::<i32>()
        .ok()         // Result → Option
        .map(|n| n * 2)
        .filter(|&n| n > 0)
        .map(|n| n + 1)
}

// ── Entry point ────────────────────────────────────────────────────────────────

pub fn run() {
    // --- Result ---
    match parse_number("42") {
        Ok(n) => println!("Parsed: {n}"),
        Err(e) => println!("Error: {e}"),
    }

    match parse_number("abc") {
        Ok(n) => println!("Parsed: {n}"),
        Err(e) => println!("Parse error (expected): {e}"),
    }

    println!("double_number(\"21\") = {:?}", double_number("21"));
    println!("double_number(\"bad\") = {:?}", double_number("bad"));

    println!("add_strings(\"3\",\"7\") = {:?}", add_strings("3", "7"));

    // unwrap_or / unwrap_or_else
    let value = parse_number("nope").unwrap_or(0);
    println!("unwrap_or(0) = {value}");

    let value2 = parse_number("nope").unwrap_or_else(|_| -1);
    println!("unwrap_or_else = {value2}");

    // map / and_then
    let doubled = parse_number("5").map(|n| n * 2);
    println!("map(*2) = {:?}", doubled);

    let chained = parse_number("10")
        .and_then(|n| if n > 0 { Ok(n) } else { Err("ten".parse::<i32>().unwrap_err()) });
    println!("and_then = {:?}", chained);

    // --- Option ---
    let nums = vec![1, 3, 5, 8, 9];
    println!("first_even index = {:?}", first_even(&nums));
    println!("first = {:?}", first(&nums));

    println!("option_chain(\"3\") = {:?}", option_chain("3"));
    println!("option_chain(\"-5\") = {:?}", option_chain("-5"));
    println!("option_chain(\"bad\") = {:?}", option_chain("bad"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid() {
        assert_eq!(parse_number("42"), Ok(42));
    }

    #[test]
    fn parse_invalid() {
        assert!(parse_number("abc").is_err());
    }

    #[test]
    fn double_valid() {
        assert_eq!(double_number("7"), Ok(14));
    }

    #[test]
    fn add_strings_ok() {
        assert_eq!(add_strings("3", "4"), Ok(7));
    }

    #[test]
    fn add_strings_err() {
        assert!(add_strings("3", "x").is_err());
    }

    #[test]
    fn first_even_found() {
        assert_eq!(first_even(&[1, 3, 4, 5]), Some(2));
    }

    #[test]
    fn first_even_none() {
        assert_eq!(first_even(&[1, 3, 5]), None);
    }

    #[test]
    fn option_chain_positive() {
        assert_eq!(option_chain("3"), Some(7));
    }

    #[test]
    fn option_chain_negative() {
        assert_eq!(option_chain("-5"), None);
    }

    #[test]
    fn option_chain_bad_input() {
        assert_eq!(option_chain("abc"), None);
    }
}
