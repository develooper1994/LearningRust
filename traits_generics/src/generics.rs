//! Generic functions, structs, and enums.

use std::fmt::Display;

// ── Generic function ───────────────────────────────────────────────────────────

/// Returns the largest element in a non-empty slice.
/// Requires `T: PartialOrd + Copy`.
pub fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in &list[1..] {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// ── Generic struct ─────────────────────────────────────────────────────────────

/// A generic pair of values (may be different types).
#[derive(Debug, PartialEq)]
pub struct Pair<T, U> {
    pub first: T,
    pub second: U,
}

impl<T, U> Pair<T, U> {
    pub fn new(first: T, second: U) -> Self {
        Self { first, second }
    }
}

/// A method only available when both types implement `Display + PartialOrd`.
impl<T: Display + PartialOrd, U: Display + PartialOrd> Pair<T, U> {
    pub fn cmp_display(&self) {
        println!("first={}, second={}", self.first, self.second);
    }
}

// ── Generic stack ──────────────────────────────────────────────────────────────

/// A simple generic stack backed by a `Vec`.
#[derive(Debug)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn size(&self) -> usize {
        self.items.len()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

// ── Generic wrapper ────────────────────────────────────────────────────────────

/// Wraps any value – demonstrates a generic newtype.
#[derive(Debug, PartialEq)]
pub struct Wrapper<T>(pub T);

impl<T: Display> Display for Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Wrapper({})", self.0)
    }
}

/// Entry point.
pub fn run() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));

    let pair = Pair::new(5, 10);
    pair.cmp_display();
    println!("Pair: {:?}", pair);

    let mut stack: Stack<i32> = Stack::new();
    println!("Stack is_empty: {}", stack.is_empty());
    stack.push(1);
    stack.push(2);
    stack.push(3);
    println!("Stack size: {}", stack.size());
    println!("Peek: {:?}", stack.peek());
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
    println!("Stack is_empty after drain: {}", stack.is_empty());

    let w = Wrapper(42);
    println!("{w}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_numbers() {
        assert_eq!(largest(&[3, 1, 4, 1, 5, 9]), 9);
    }

    #[test]
    fn largest_chars() {
        assert_eq!(largest(&['a', 'z', 'm']), 'z');
    }

    #[test]
    fn stack_push_pop() {
        let mut s: Stack<i32> = Stack::new();
        assert!(s.is_empty());
        s.push(10);
        s.push(20);
        assert_eq!(s.size(), 2);
        assert_eq!(s.pop(), Some(20));
        assert_eq!(s.pop(), Some(10));
        assert_eq!(s.pop(), None);
        assert!(s.is_empty());
    }

    #[test]
    fn stack_peek() {
        let mut s: Stack<&str> = Stack::new();
        s.push("a");
        s.push("b");
        assert_eq!(s.peek(), Some(&"b"));
        assert_eq!(s.size(), 2); // peek does not remove
    }

    #[test]
    fn pair_equality() {
        let p1 = Pair::new(1, "x");
        let p2 = Pair::new(1, "x");
        assert_eq!(p1, p2);
    }

    #[test]
    fn wrapper_display() {
        let w = Wrapper(7u32);
        assert_eq!(format!("{w}"), "Wrapper(7)");
    }
}
