//! Slices: string slices (&str) and array/Vec slices.

/// Demonstrates string and array slices.
pub fn run() {
    // --- String slices ---
    let sentence = String::from("hello world");
    let first = first_word(&sentence);
    println!("First word of '{sentence}': '{first}'");

    let literal: &str = "I am a string literal (already a slice)";
    println!("{literal}");

    // Slicing a String
    let hello = &sentence[0..5];
    let world = &sentence[6..11];
    println!("{hello} + {world}");

    // --- Array / slice ---
    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4]; // &[i32]
    println!("Middle slice: {:?}", middle);

    let sum = sum_slice(middle);
    println!("Sum of middle slice = {sum}");

    // Vec slice
    let v: Vec<i32> = vec![1, 2, 3, 4, 5];
    println!("Max of vec = {}", max_slice(&v));
}

/// Returns a string slice (&str) for the first word in a string.
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s // whole string is the first word
}

/// Sums all elements in an integer slice.
fn sum_slice(slice: &[i32]) -> i32 {
    slice.iter().sum()
}

/// Returns the maximum value in a non-empty integer slice.
fn max_slice(slice: &[i32]) -> i32 {
    *slice.iter().max().expect("slice must not be empty")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_single() {
        assert_eq!(first_word("hello"), "hello");
    }

    #[test]
    fn first_word_multiple() {
        assert_eq!(first_word("hello world"), "hello");
    }

    #[test]
    fn sum_slice_test() {
        assert_eq!(sum_slice(&[1, 2, 3, 4]), 10);
        assert_eq!(sum_slice(&[]), 0);
    }

    #[test]
    fn max_slice_test() {
        assert_eq!(max_slice(&[3, 1, 4, 1, 5, 9, 2, 6]), 9);
    }
}
