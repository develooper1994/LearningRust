//! # Traits & Generics
//!
//! This crate demonstrates:
//! - Defining and implementing traits
//! - Default trait implementations
//! - Trait bounds on generic functions and structs
//! - The `Display` and `Debug` traits from std
//! - Dynamic dispatch with trait objects (`dyn Trait`)

mod generics;
mod traits;

fn main() {
    println!("=== Traits & Generics ===\n");

    println!("--- Traits ---");
    traits::run();

    println!("\n--- Generics ---");
    generics::run();
}
