//! # Ownership
//!
//! This crate demonstrates Rust's core memory model:
//! - Ownership and move semantics
//! - Borrowing (shared `&T` and mutable `&mut T` references)
//! - String slices and array slices
//! - Lifetime annotations

mod borrowing;
mod lifetimes;
mod ownership;
mod slices;

fn main() {
    println!("=== Rust Ownership ===\n");

    println!("--- Ownership & Move ---");
    ownership::run();

    println!("\n--- Borrowing ---");
    borrowing::run();

    println!("\n--- Slices ---");
    slices::run();

    println!("\n--- Lifetimes ---");
    lifetimes::run();
}
