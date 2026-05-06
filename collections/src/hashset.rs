//! HashSet<T>: creation, membership, and set operations.

use std::collections::HashSet;

/// Entry point.
pub fn run() {
    // --- Creation ---
    let mut set: HashSet<i32> = HashSet::new();
    set.insert(1);
    set.insert(2);
    set.insert(3);
    set.insert(2); // duplicate – ignored
    println!("Set size (should be 3): {}", set.len());
    println!("Contains 2: {}", set.contains(&2));
    println!("Contains 5: {}", set.contains(&5));

    // --- From iterator ---
    let a: HashSet<i32> = vec![1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = vec![3, 4, 5, 6].into_iter().collect();

    // Union
    let mut union: Vec<i32> = a.union(&b).copied().collect();
    union.sort();
    println!("Union: {:?}", union);

    // Intersection
    let mut intersection: Vec<i32> = a.intersection(&b).copied().collect();
    intersection.sort();
    println!("Intersection: {:?}", intersection);

    // Difference (a – b)
    let mut diff: Vec<i32> = a.difference(&b).copied().collect();
    diff.sort();
    println!("Difference a-b: {:?}", diff);

    // Symmetric difference
    let mut sym: Vec<i32> = a.symmetric_difference(&b).copied().collect();
    sym.sort();
    println!("Symmetric difference: {:?}", sym);

    // unique helper
    let dupes = vec![1, 2, 2, 3, 3, 3, 4];
    let mut u = unique(&dupes);
    u.sort();
    println!("Unique elements: {:?}", u);

    // Subset / superset
    let c: HashSet<i32> = vec![1, 2].into_iter().collect();
    println!("{{1,2}} is subset of a: {}", c.is_subset(&a));
    println!("a is superset of {{1,2}}: {}", a.is_superset(&c));
}

/// Returns unique elements from a slice.
pub fn unique<T: Eq + std::hash::Hash + Clone>(items: &[T]) -> Vec<T> {
    let set: HashSet<T> = items.iter().cloned().collect();
    let mut v: Vec<T> = set.into_iter().collect();
    v.sort_by(|_a, _b| std::cmp::Ordering::Equal); // stable but unordered
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_duplicates() {
        let mut s: HashSet<i32> = HashSet::new();
        s.insert(1);
        s.insert(1);
        s.insert(2);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn intersection() {
        let a: HashSet<i32> = vec![1, 2, 3].into_iter().collect();
        let b: HashSet<i32> = vec![2, 3, 4].into_iter().collect();
        let mut inter: Vec<i32> = a.intersection(&b).copied().collect();
        inter.sort();
        assert_eq!(inter, vec![2, 3]);
    }

    #[test]
    fn subset() {
        let a: HashSet<i32> = vec![1, 2, 3].into_iter().collect();
        let b: HashSet<i32> = vec![1, 2].into_iter().collect();
        assert!(b.is_subset(&a));
    }

    #[test]
    fn unique_test() {
        let v = vec![1, 2, 2, 3, 3, 3];
        let mut u = unique(&v);
        u.sort();
        assert_eq!(u, vec![1, 2, 3]);
    }
}
