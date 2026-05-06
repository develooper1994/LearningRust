//! Variables, mutability, shadowing, and data types.

/// Demonstrates variables, mutability, shadowing, and common data types.
pub fn run() {
    // Immutable variable
    let x = 5;
    println!("Immutable x = {x}");

    // Mutable variable
    let mut y = 10;
    println!("Mutable y = {y}");
    y += 1;
    println!("After y += 1, y = {y}");

    // Shadowing – reuse a name with a different type or value
    let spaces = "   ";
    let spaces = spaces.len(); // shadow with usize
    println!("Shadowed spaces (length) = {spaces}");

    // Constants – always immutable, type must be annotated
    const MAX_POINTS: u32 = 100_000;
    println!("Constant MAX_POINTS = {MAX_POINTS}");

    // --- Scalar types ---
    let integer: i32 = -42;
    let unsigned: u64 = 1_000_000;
    let float: f64 = 3.14;
    let boolean: bool = true;
    let character: char = '😊';

    println!(
        "integer={integer}, unsigned={unsigned}, float={float}, bool={boolean}, char={character}"
    );

    // --- Compound types: tuple ---
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (a, b, c) = tup; // destructuring
    println!("Tuple destructured: a={a}, b={b}, c={c}");
    println!("Tuple index access: tup.0={}", tup.0);

    // --- Compound types: array ---
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {:?}, first={}, len={}", arr, arr[0], arr.len());

    // Repeat syntax
    let zeros = [0; 4];
    println!("Zeros array: {:?}", zeros);
}

#[cfg(test)]
mod tests {
    #[test]
    fn shadowing_changes_value() {
        let x = 5;
        let x = x + 1; // shadow
        assert_eq!(x, 6);
    }

    #[test]
    fn shadowing_changes_type() {
        let s = "hello";
        let s = s.len();
        assert_eq!(s, 5_usize);
    }

    #[test]
    fn array_length() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(arr.len(), 5);
    }

    #[test]
    fn tuple_destructure() {
        let tup = (1, 2.0, 'a');
        let (a, b, c) = tup;
        assert_eq!(a, 1);
        assert_eq!(b, 2.0_f64);
        assert_eq!(c, 'a');
    }
}
