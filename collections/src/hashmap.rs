//! HashMap<K, V>: creation, insertion, lookup, entry API, and iteration.

use std::collections::HashMap;

/// Counts word frequencies in a text.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word.to_lowercase()).or_insert(0);
        *count += 1;
    }
    map
}

/// Returns the key with the highest value.
pub fn most_frequent<'a>(map: &'a HashMap<String, usize>) -> Option<(&'a String, usize)> {
    map.iter().max_by_key(|(_, &v)| v).map(|(k, &v)| (k, v))
}

/// Entry point.
pub fn run() {
    // --- Creation and insertion ---
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Alice"), 10);
    scores.insert(String::from("Bob"), 20);
    scores.insert(String::from("Charlie"), 15);
    println!("Scores: {:?}", scores);

    // --- Lookup ---
    if let Some(score) = scores.get("Alice") {
        println!("Alice's score: {score}");
    }

    // --- Contains key ---
    println!("Has Dave? {}", scores.contains_key("Dave"));

    // --- Entry API: insert only if absent ---
    scores.entry(String::from("Dave")).or_insert(5);
    scores.entry(String::from("Alice")).or_insert(999); // Alice already exists
    println!("After entry: Alice={}", scores["Alice"]);

    // --- Update based on existing value ---
    let text = "hello world wonderful world hello hello";
    let counts = word_count(text);
    let mut items: Vec<_> = counts.iter().collect();
    items.sort_by_key(|(k, _)| k.as_str());
    for (word, count) in &items {
        println!("  '{word}': {count}");
    }

    if let Some((word, count)) = most_frequent(&counts) {
        println!("Most frequent: '{word}' ({count}x)");
    }

    // --- Iteration ---
    println!("All scores:");
    let mut names: Vec<&String> = scores.keys().collect();
    names.sort();
    for name in names {
        println!("  {name} -> {}", scores[name]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_basic() {
        let counts = word_count("the quick brown fox the");
        assert_eq!(counts["the"], 2);
        assert_eq!(counts["fox"], 1);
    }

    #[test]
    fn word_count_case_insensitive() {
        let counts = word_count("Hello hello HELLO");
        assert_eq!(counts["hello"], 3);
    }

    #[test]
    fn entry_does_not_overwrite() {
        let mut map: HashMap<&str, i32> = HashMap::new();
        map.insert("key", 42);
        map.entry("key").or_insert(0);
        assert_eq!(map["key"], 42);
    }

    #[test]
    fn entry_inserts_when_absent() {
        let mut map: HashMap<&str, i32> = HashMap::new();
        map.entry("key").or_insert(99);
        assert_eq!(map["key"], 99);
    }

    #[test]
    fn most_frequent_test() {
        let mut map = HashMap::new();
        map.insert(String::from("a"), 3);
        map.insert(String::from("b"), 7);
        map.insert(String::from("c"), 2);
        let (word, count) = most_frequent(&map).unwrap();
        assert_eq!(word, "b");
        assert_eq!(count, 7);
    }
}
