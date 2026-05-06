//! Functions: parameters, return values, and expressions vs. statements.

/// Demonstrates function definitions, parameters, multiple return values via tuple,
/// and the distinction between expressions and statements.
pub fn run() {
    println!("add(3, 4) = {}", add(3, 4));
    println!("square(5) = {}", square(5));

    let (min, max) = min_max(&[3, 1, 4, 1, 5, 9, 2, 6]);
    println!("min={min}, max={max}");

    println!("factorial(6) = {}", factorial(6));
    println!("fibonacci(8) = {}", fibonacci(8));
    println!("is_even(10) = {}", is_even(10));
    println!("is_even(7)  = {}", is_even(7));
}

/// Returns the sum of two integers.
/// The last expression without a semicolon is the implicit return value.
fn add(a: i32, b: i32) -> i32 {
    a + b // expression – no semicolon
}

/// Returns the square of a number.
fn square(n: i32) -> i32 {
    n * n
}

/// Returns the (minimum, maximum) of a non-empty slice.
fn min_max(slice: &[i32]) -> (i32, i32) {
    let mut min = slice[0];
    let mut max = slice[0];
    for &val in &slice[1..] {
        if val < min {
            min = val;
        }
        if val > max {
            max = val;
        }
    }
    (min, max)
}

/// Computes n! iteratively.
fn factorial(n: u64) -> u64 {
    (1..=n).product()
}

/// Returns the nth Fibonacci number (0-indexed).
fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        return n as u64;
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    b
}

/// Returns true if n is even.
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_square() {
        assert_eq!(square(0), 0);
        assert_eq!(square(4), 16);
    }

    #[test]
    fn test_min_max() {
        let (min, max) = min_max(&[3, 1, 4, 1, 5, 9]);
        assert_eq!(min, 1);
        assert_eq!(max, 9);
    }

    #[test]
    fn test_factorial() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3_628_800);
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(7), 13);
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn test_is_even() {
        assert!(is_even(0));
        assert!(is_even(4));
        assert!(!is_even(3));
    }
}
