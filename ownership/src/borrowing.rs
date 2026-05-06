//! Borrowing: shared (&T) and mutable (&mut T) references.

/// Demonstrates shared and mutable references.
pub fn run() {
    let s = String::from("hello");

    // Shared (immutable) borrow – does not take ownership
    let len = calculate_length(&s);
    println!("'{s}' has {len} chars (borrowed)");

    // Multiple shared borrows are allowed simultaneously
    let r1 = &s;
    let r2 = &s;
    println!("r1={r1}, r2={r2}");

    // Mutable borrow
    let mut text = String::from("hello");
    append_world(&mut text);
    println!("After append: {text}");

    // Only one mutable borrow at a time
    let mut data = vec![1, 2, 3];
    push_value(&mut data, 4);
    println!("Vec after push: {:?}", data);

    // Non-lexical lifetimes: a shared borrow can coexist once the mutable borrow ends
    let mut s2 = String::from("foo");
    {
        let m = &mut s2;
        m.push_str("bar");
    } // mutable borrow ends here
    println!("s2 after mutation: {s2}");
    let shared = &s2; // shared borrow is fine now
    println!("shared = {shared}");
}

/// Borrows a String without taking ownership.
fn calculate_length(s: &String) -> usize {
    s.len()
}

/// Mutably borrows and modifies a String.
fn append_world(s: &mut String) {
    s.push_str(", world");
}

/// Mutably borrows a Vec and appends a value.
fn push_value(v: &mut Vec<i32>, val: i32) {
    v.push(val);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrow_does_not_consume() {
        let s = String::from("hello");
        let len = calculate_length(&s);
        assert_eq!(len, 5);
        assert_eq!(s, "hello"); // still valid
    }

    #[test]
    fn mutable_borrow_modifies() {
        let mut s = String::from("hello");
        append_world(&mut s);
        assert_eq!(s, "hello, world");
    }

    #[test]
    fn push_value_test() {
        let mut v = vec![1, 2, 3];
        push_value(&mut v, 99);
        assert_eq!(v, vec![1, 2, 3, 99]);
    }
}
