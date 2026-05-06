//! # Structs & Enums
//!
//! This crate demonstrates:
//! - Defining and instantiating structs (named, tuple, unit)
//! - Method syntax and associated functions
//! - Enums with data and the `Option<T>` type
//! - Pattern matching with `match` and `if let`

mod enums;
mod structs;

fn main() {
    println!("=== Structs & Enums ===\n");

    println!("--- Structs ---");
    structs::run();

    println!("\n--- Enums & Pattern Matching ---");
    enums::run();
}
