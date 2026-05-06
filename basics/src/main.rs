//! # Basics
//!
//! This crate demonstrates fundamental Rust concepts:
//! - Variables and mutability
//! - Scalar and compound data types
//! - Control flow (if/else, loops, match)
//! - Functions and return values

mod variables;
mod control_flow;
mod functions;

fn main() {
    println!("=== Rust Basics ===\n");

    println!("--- Variables & Data Types ---");
    variables::run();

    println!("\n--- Control Flow ---");
    control_flow::run();

    println!("\n--- Functions ---");
    functions::run();
}
