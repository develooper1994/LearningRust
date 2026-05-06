//! # Error Handling
//!
//! This crate demonstrates:
//! - `Option<T>` combinators
//! - `Result<T, E>` and the `?` operator
//! - Custom error types with `std::fmt::Display`
//! - Panic vs. recoverable errors

mod custom_errors;
mod result_option;

fn main() {
    println!("=== Error Handling ===\n");

    println!("--- Result & Option ---");
    result_option::run();

    println!("\n--- Custom Errors ---");
    custom_errors::run();
}
