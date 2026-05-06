//! Control flow: if/else, loops, while, for, and match.

/// Demonstrates if/else, loops, while, for, and match expressions.
pub fn run() {
    // --- if / else if / else ---
    let number = 7;
    if number < 0 {
        println!("{number} is negative");
    } else if number == 0 {
        println!("{number} is zero");
    } else {
        println!("{number} is positive");
    }

    // if is an expression – can be used on the right-hand side
    let description = if number % 2 == 0 { "even" } else { "odd" };
    println!("{number} is {description}");

    // --- loop with a return value ---
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // return value from loop
        }
    };
    println!("Loop result = {result}"); // 10

    // --- while loop ---
    let mut n = 3;
    while n > 0 {
        print!("{n}... ");
        n -= 1;
    }
    println!("Go!");

    // --- for loop over a range ---
    print!("Squares: ");
    for i in 1..=5 {
        print!("{} ", i * i);
    }
    println!();

    // --- for loop over a collection ---
    let animals = ["cat", "dog", "bird"];
    for animal in &animals {
        print!("{animal} ");
    }
    println!();

    // --- match expression ---
    let coin = 25u32;
    let name = match coin {
        1 => "penny",
        5 => "nickel",
        10 => "dime",
        25 => "quarter",
        _ => "unknown",
    };
    println!("Coin {coin}¢ is a {name}");

    // match with guards
    let pair = (0, -2);
    let desc = match pair {
        (x, y) if x == y => "equal",
        (x, _) if x > 0 => "x is positive",
        (_, y) if y < 0 => "y is negative",
        _ => "other",
    };
    println!("Pair {:?} -> {desc}", pair);
}

#[cfg(test)]
mod tests {
    #[test]
    fn if_expression_returns_value() {
        let x = 4;
        let result = if x % 2 == 0 { "even" } else { "odd" };
        assert_eq!(result, "even");
    }

    #[test]
    fn loop_break_value() {
        let mut i = 0;
        let val = loop {
            i += 1;
            if i == 3 {
                break i * 10;
            }
        };
        assert_eq!(val, 30);
    }

    #[test]
    fn for_range_sum() {
        let sum: i32 = (1..=5).sum();
        assert_eq!(sum, 15);
    }

    #[test]
    fn match_coin() {
        let name = match 10u32 {
            1 => "penny",
            5 => "nickel",
            10 => "dime",
            25 => "quarter",
            _ => "unknown",
        };
        assert_eq!(name, "dime");
    }
}
