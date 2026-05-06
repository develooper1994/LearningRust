//! Iterators: adapters, consumers, and a custom Iterator implementation.

// ── Custom Iterator ────────────────────────────────────────────────────────────

/// An infinite counter that yields successive integers starting from `start`,
/// incrementing by `step`.
pub struct Counter {
    current: u64,
    step: u64,
}

impl Counter {
    pub fn new(start: u64, step: u64) -> Self {
        Self { current: start, step }
    }
}

impl Iterator for Counter {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.current;
        self.current = self.current.saturating_add(self.step);
        Some(value) // infinite – never returns None
    }
}

/// A Fibonacci iterator.
pub struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    pub fn new() -> Self {
        Self { a: 0, b: 1 }
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.a;
        (self.a, self.b) = (self.b, self.a + self.b);
        Some(next)
    }
}

// ── Entry point ────────────────────────────────────────────────────────────────

pub fn run() {
    // --- Basic iterator usage ---
    let v = vec![1, 2, 3, 4, 5];
    let mut iter = v.iter();
    println!("next(): {:?}", iter.next());
    println!("next(): {:?}", iter.next());

    // --- map / filter / collect ---
    let result: Vec<i32> = v.iter()
        .filter(|&&x| x % 2 != 0)
        .map(|&x| x * x)
        .collect();
    println!("Odd squares: {:?}", result);

    // --- flat_map ---
    let words = vec!["hello world", "foo bar baz"];
    let tokens: Vec<&str> = words.iter()
        .flat_map(|s| s.split_whitespace())
        .collect();
    println!("Tokens: {:?}", tokens);

    // --- zip ---
    let names = vec!["Alice", "Bob", "Charlie"];
    let scores = vec![90, 85, 92];
    let pairs: Vec<(&str, i32)> = names.into_iter().zip(scores.into_iter()).collect();
    println!("Pairs: {:?}", pairs);

    // --- chain ---
    let a = vec![1, 2, 3];
    let b = vec![4, 5, 6];
    let chained: Vec<i32> = a.into_iter().chain(b.into_iter()).collect();
    println!("Chained: {:?}", chained);

    // --- take / skip ---
    let first_three: Vec<i32> = (1..).take(3).collect();
    println!("First three: {:?}", first_three);
    let skip_two: Vec<i32> = (1..=5).skip(2).collect();
    println!("Skip two: {:?}", skip_two);

    // --- Consuming adapters ---
    let nums = vec![1, 2, 3, 4, 5];
    let sum: i32 = nums.iter().sum();
    let product: i32 = nums.iter().product();
    let count = nums.iter().filter(|&&x| x > 2).count();
    println!("sum={sum}, product={product}, count>2={count}");

    let max = nums.iter().max();
    let min = nums.iter().min();
    println!("max={:?}, min={:?}", max, min);

    // --- fold ---
    let factorial: u64 = (1u64..=6).fold(1, |acc, x| acc * x);
    println!("6! = {factorial}");

    // --- any / all ---
    let has_even = nums.iter().any(|&x| x % 2 == 0);
    let all_positive = nums.iter().all(|&x| x > 0);
    println!("has_even={has_even}, all_positive={all_positive}");

    // --- enumerate ---
    for (i, val) in nums.iter().enumerate() {
        print!("[{i}]={val} ");
    }
    println!();

    // --- Custom iterators ---
    let counter: Vec<u64> = Counter::new(0, 2).take(5).collect();
    println!("Counter (step 2): {:?}", counter);

    let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("Fibonacci: {:?}", fibs);

    // Combining custom iterators with adapters
    let fib_sum: u64 = Fibonacci::new().take(10).sum();
    println!("Sum of first 10 Fibonacci: {fib_sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_filter_collect() {
        let v: Vec<i32> = (1..=5)
            .filter(|x| x % 2 == 0)
            .map(|x| x * 10)
            .collect();
        assert_eq!(v, vec![20, 40]);
    }

    #[test]
    fn fold_sum() {
        let sum: i32 = vec![1, 2, 3, 4].into_iter().fold(0, |acc, x| acc + x);
        assert_eq!(sum, 10);
    }

    #[test]
    fn counter_step_2() {
        let v: Vec<u64> = Counter::new(0, 2).take(5).collect();
        assert_eq!(v, vec![0, 2, 4, 6, 8]);
    }

    #[test]
    fn counter_step_1() {
        let v: Vec<u64> = Counter::new(1, 1).take(5).collect();
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn fibonacci_first_ten() {
        let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
        assert_eq!(fibs, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
    }

    #[test]
    fn fibonacci_sum() {
        let sum: u64 = Fibonacci::new().take(10).sum();
        assert_eq!(sum, 88);
    }

    #[test]
    fn zip_pairs() {
        let a = vec![1, 2, 3];
        let b = vec!["a", "b", "c"];
        let pairs: Vec<_> = a.into_iter().zip(b.into_iter()).collect();
        assert_eq!(pairs, vec![(1, "a"), (2, "b"), (3, "c")]);
    }

    #[test]
    fn flat_map_words() {
        let sentences = vec!["hello world", "foo bar"];
        let words: Vec<&str> = sentences.iter()
            .flat_map(|s| s.split_whitespace())
            .collect();
        assert_eq!(words, vec!["hello", "world", "foo", "bar"]);
    }
}
