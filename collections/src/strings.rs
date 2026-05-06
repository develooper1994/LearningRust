//! String: UTF-8 owned strings, slices, and common operations.

/// Entry point.
pub fn run() {
    // --- Creation ---
    let s1 = String::new();
    println!("Empty string len: {}", s1.len());

    let s2 = String::from("hello");
    let s3 = "world".to_string();
    println!("s2={s2}, s3={s3}");

    // --- Concatenation ---
    let s4 = s2 + ", " + &s3; // s2 is moved
    println!("Concatenated: {s4}");

    let tic = String::from("tic");
    let tac = String::from("tac");
    let toe = String::from("toe");
    let combined = format!("{tic}-{tac}-{toe}"); // no ownership transfer
    println!("format!: {combined}");
    println!("Still accessible: {tic}, {tac}, {toe}");

    // --- Pushing ---
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');
    println!("After push: {s}");

    // --- Slicing (by byte index) ---
    let hello = "Здравствуйте"; // Cyrillic – each char is 2 bytes
    let slice = &hello[0..4]; // first two Cyrillic characters
    println!("Cyrillic slice: {slice}");

    // --- Iteration ---
    let word = "नमस्ते"; // Devanagari
    print!("Chars in '{word}': ");
    for c in word.chars() {
        print!("{c} ");
    }
    println!();

    print!("Bytes: ");
    for b in "hello".bytes() {
        print!("{b} ");
    }
    println!();

    // --- Common string methods ---
    let sentence = "  Hello, World!  ";
    println!("trim: '{}'", sentence.trim());
    println!("to_lowercase: '{}'", sentence.trim().to_lowercase());
    println!("to_uppercase: '{}'", sentence.trim().to_uppercase());
    println!("contains 'World': {}", sentence.contains("World"));
    println!("replace: '{}'", sentence.trim().replace("World", "Rust"));

    let csv = "one,two,three,four";
    let parts: Vec<&str> = csv.split(',').collect();
    println!("Split: {:?}", parts);
    println!("Join: {}", parts.join(" | "));

    println!("starts_with 'one': {}", csv.starts_with("one"));
    println!("ends_with 'four': {}", csv.ends_with("four"));

    // --- reverse / palindrome ---
    let reversed = reverse_string("hello");
    println!("Reversed 'hello': {reversed}");
    println!("'racecar' is palindrome: {}", is_palindrome("racecar"));
    println!("'hello' is palindrome: {}", is_palindrome("hello"));
}

/// Reverses a UTF-8 string by character.
pub fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

/// Returns true if `s` is a palindrome (case-insensitive, ignores spaces).
pub fn is_palindrome(s: &str) -> bool {
    let clean: String = s.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_lowercase().next().unwrap())
        .collect();
    clean == clean.chars().rev().collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_ascii() {
        assert_eq!(reverse_string("hello"), "olleh");
    }

    #[test]
    fn reverse_empty() {
        assert_eq!(reverse_string(""), "");
    }

    #[test]
    fn palindrome_true() {
        assert!(is_palindrome("racecar"));
        assert!(is_palindrome("A man a plan a canal Panama"));
    }

    #[test]
    fn palindrome_false() {
        assert!(!is_palindrome("hello"));
    }

    #[test]
    fn string_operations() {
        let mut s = String::from("hello");
        s.push_str(", world");
        assert_eq!(s, "hello, world");
        assert!(s.contains("world"));
        assert_eq!(s.to_uppercase(), "HELLO, WORLD");
    }
}
