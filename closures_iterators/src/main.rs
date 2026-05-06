//! # Closures & Iterators
//!
//! This crate demonstrates:
//! - Closures: syntax, capturing environment, `Fn`/`FnMut`/`FnOnce`
//! - Iterator trait and lazy evaluation
//! - Iterator adapters: `map`, `filter`, `flat_map`, `zip`, `take`, `skip`, `chain`
//! - Consuming adapters: `collect`, `sum`, `product`, `count`, `fold`
//! - Implementing a custom iterator

mod closures;
mod iterators;

fn main() {
    println!("=== Closures & Iterators ===\n");

    println!("--- Closures ---");
    closures::run();

    println!("\n--- Iterators ---");
    iterators::run();
}
