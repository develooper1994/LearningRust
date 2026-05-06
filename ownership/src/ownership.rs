//! Ownership and move semantics.

/// Demonstrates ownership rules and move semantics.
pub fn run() {
    // --- Stack types are copied (Copy trait) ---
    let x = 5;
    let y = x; // Copy – x is still valid
    println!("x={x}, y={y}");

    // --- Heap types are moved ---
    let s1 = String::from("hello");
    let s2 = s1; // move – s1 is no longer valid
    // println!("{s1}"); // would not compile
    println!("s2 = {s2}");

    // --- Clone to keep the original ---
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3={s3}, s4={s4}");

    // --- Ownership and functions ---
    let s = String::from("ownership");
    let len = calculate_length_by_value(s); // s is moved into the function
    // s is no longer valid here
    println!("String had {len} characters");

    // To use the string again, the function must return ownership
    let s = String::from("returned");
    let (s, len) = takes_and_returns(s);
    println!("'{s}' has {len} chars");
}

/// Consumes the String (takes ownership) and returns its length.
fn calculate_length_by_value(s: String) -> usize {
    s.len()
}

/// Takes ownership and gives it back together with the length.
fn takes_and_returns(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_by_value() {
        let s = String::from("hello");
        assert_eq!(calculate_length_by_value(s), 5);
    }

    #[test]
    fn takes_and_returns_roundtrip() {
        let s = String::from("rust");
        let (returned, len) = takes_and_returns(s);
        assert_eq!(returned, "rust");
        assert_eq!(len, 4);
    }

    #[test]
    fn clone_keeps_original() {
        let s1 = String::from("hello");
        let s2 = s1.clone();
        assert_eq!(s1, s2);
    }
}
