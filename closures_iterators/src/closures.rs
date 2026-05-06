//! Closures: syntax, capturing, and the Fn trait family.

/// Applies a closure to each element and returns a new Vec.
pub fn apply_to_all<T, U, F>(items: &[T], f: F) -> Vec<U>
where
    F: Fn(&T) -> U,
{
    items.iter().map(f).collect()
}

/// Counts items matching a predicate.
pub fn count_if<T, F: Fn(&T) -> bool>(items: &[T], predicate: F) -> usize {
    items.iter().filter(|x| predicate(*x)).count()
}

/// Applies a `FnMut` closure repeatedly, threading state through it.
pub fn running_totals(numbers: &[i32]) -> Vec<i32> {
    let mut total = 0;
    numbers
        .iter()
        .map(|&n| {
            total += n;
            total
        })
        .collect()
}

/// Consumes a value once (`FnOnce`).
pub fn consume_greeting(greeting: String) -> impl FnOnce() -> String {
    move || greeting + ", Rust!"
}

/// Higher-order function: returns a closure that adds `n` to its argument.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// Memoisation using a mutable closure (captures `HashMap`).
pub fn make_memoised_square() -> impl FnMut(u64) -> u64 {
    let mut cache = std::collections::HashMap::new();
    move |n| *cache.entry(n).or_insert_with(|| n * n)
}

/// Entry point.
pub fn run() {
    // --- Closure syntax forms ---
    let add = |a: i32, b: i32| -> i32 { a + b };
    let double = |x: i32| x * 2; // single-expression, no braces needed
    let greet = |name: &str| println!("Hello, {name}!");

    println!("add(3, 4) = {}", add(3, 4));
    println!("double(7) = {}", double(7));
    greet("World");

    // --- Capturing environment ---
    let base = 100;
    let add_base = |x| x + base; // borrows `base`
    println!("add_base(5) = {}", add_base(5));

    // Move closure
    let name = String::from("Alice");
    let say_hi = move || println!("Hi from {}!", name); // name is moved
    say_hi();

    // --- Fn / FnMut / FnOnce ---
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled = apply_to_all(&numbers, |&x| x * 2);
    println!("Doubled: {:?}", doubled);

    let evens = count_if(&numbers, |&x| x % 2 == 0);
    println!("Even count: {evens}");

    let totals = running_totals(&numbers);
    println!("Running totals: {:?}", totals);

    let greet_once = consume_greeting(String::from("Hello"));
    println!("{}", greet_once());

    // --- Higher-order functions ---
    let add5 = make_adder(5);
    println!("add5(10) = {}", add5(10));
    println!("add5(20) = {}", add5(20));

    // --- Memoised closure ---
    let mut sq = make_memoised_square();
    println!("sq(4) = {}", sq(4));
    println!("sq(4) again = {}", sq(4)); // from cache
    println!("sq(5) = {}", sq(5));

    // --- Sorting with closure comparator ---
    let mut words = vec!["banana", "apple", "cherry", "date"];
    words.sort_by(|a, b| a.len().cmp(&b.len()));
    println!("Sorted by length: {:?}", words);

    words.sort_by_key(|w| w.len());
    println!("sort_by_key: {:?}", words);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_to_all_doubles() {
        let v = vec![1, 2, 3];
        let r = apply_to_all(&v, |&x| x * 2);
        assert_eq!(r, vec![2, 4, 6]);
    }

    #[test]
    fn count_if_evens() {
        let v = vec![1, 2, 3, 4, 5, 6];
        assert_eq!(count_if(&v, |&x| x % 2 == 0), 3);
    }

    #[test]
    fn running_totals_test() {
        assert_eq!(running_totals(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    }

    #[test]
    fn make_adder_test() {
        let add10 = make_adder(10);
        assert_eq!(add10(5), 15);
        assert_eq!(add10(-5), 5);
    }

    #[test]
    fn memoised_square() {
        let mut sq = make_memoised_square();
        assert_eq!(sq(3), 9);
        assert_eq!(sq(3), 9);
        assert_eq!(sq(10), 100);
    }

    #[test]
    fn consume_greeting_once() {
        let f = consume_greeting(String::from("Hi"));
        assert_eq!(f(), "Hi, Rust!");
    }
}
