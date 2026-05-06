//! # Collections
//!
//! This crate demonstrates Rust's standard collections:
//! - `Vec<T>` – growable list
//! - `HashMap<K, V>` – hash map
//! - `HashSet<T>` – hash set
//! - `String` – UTF-8 encoded owned string

mod hashmap;
mod hashset;
mod strings;
mod vectors;

fn main() {
    println!("=== Collections ===\n");

    println!("--- Vec ---");
    vectors::run();

    println!("\n--- HashMap ---");
    hashmap::run();

    println!("\n--- HashSet ---");
    hashset::run();

    println!("\n--- Strings ---");
    strings::run();
}
