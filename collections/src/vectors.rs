//! Vec<T>: creation, mutation, iteration, and common operations.

/// Demonstrates Vec creation, mutation, slicing, and iteration.
pub fn run() {
    // --- Creation ---
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("Pushed: {:?}", v);

    let v2 = vec![10, 20, 30, 40, 50];
    println!("Macro: {:?}", v2);

    // --- Indexing ---
    println!("v2[1] = {}", v2[1]);
    println!("v2.get(10) = {:?}", v2.get(10)); // safe, returns None

    // --- Iteration ---
    let sum: i32 = v2.iter().sum();
    println!("Sum = {sum}");

    // Mutable iteration
    let mut prices = vec![100, 200, 300];
    for p in &mut prices {
        *p = (*p as f64 * 1.1) as i32; // 10 % increase
    }
    println!("After 10% increase: {:?}", prices);

    // --- Sorting ---
    let mut nums = vec![3, 1, 4, 1, 5, 9, 2, 6];
    nums.sort();
    println!("Sorted: {:?}", nums);

    nums.dedup();
    println!("Deduped: {:?}", nums);

    // --- Retain ---
    let mut evens = vec![1, 2, 3, 4, 5, 6];
    evens.retain(|&x| x % 2 == 0);
    println!("Even numbers: {:?}", evens);

    let values = vec![4.0, 2.0, 7.0, 1.0, 5.0];
    println!("Median of {:?} = {:?}", values, median(&values));

    // --- Split at index ---
    let all = vec![0, 1, 2, 3, 4];
    let (left, right) = all.split_at(2);
    println!("Left: {:?}, Right: {:?}", left, right);

    // --- Vec of enums for heterogeneous data ---
    #[derive(Debug)]
    #[allow(dead_code)]
    enum Cell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    let row = vec![
        Cell::Int(42),
        Cell::Float(3.14),
        Cell::Text(String::from("hello")),
    ];
    for cell in &row {
        println!("  {:?}", cell);
    }
}

/// Returns the median of a sorted copy of `data`.
pub fn median(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    } else {
        Some(sorted[mid])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_and_len() {
        let mut v: Vec<i32> = Vec::new();
        v.push(1);
        v.push(2);
        assert_eq!(v.len(), 2);
    }

    #[test]
    fn retain_evens() {
        let mut v = vec![1, 2, 3, 4, 5];
        v.retain(|&x| x % 2 == 0);
        assert_eq!(v, vec![2, 4]);
    }

    #[test]
    fn median_odd() {
        assert_eq!(median(&[1.0, 3.0, 5.0]), Some(3.0));
    }

    #[test]
    fn median_even() {
        assert_eq!(median(&[1.0, 2.0, 3.0, 4.0]), Some(2.5));
    }

    #[test]
    fn median_empty() {
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn safe_get_out_of_bounds() {
        let v = vec![1, 2, 3];
        assert_eq!(v.get(10), None);
    }
}
