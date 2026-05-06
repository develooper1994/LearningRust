//! Enums with data, Option<T>, and pattern matching.

/// An enum that represents different kinds of messages a UI can receive.
#[derive(Debug, PartialEq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

impl Message {
    pub fn call(&self) {
        match self {
            Message::Quit => println!("Quit message"),
            Message::Move { x, y } => println!("Move to ({x}, {y})"),
            Message::Write(text) => println!("Write: {text}"),
            Message::ChangeColor(r, g, b) => println!("Color: ({r},{g},{b})"),
        }
    }
}

/// A simple coin enum for demonstrating match.
#[derive(Debug)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug, PartialEq)]
pub enum UsState {
    Alaska,
    Arizona,
    California,
}

impl Coin {
    /// Returns the `UsState` if this is a `Quarter`, otherwise `None`.
    pub fn state(&self) -> Option<&UsState> {
        match self {
            Coin::Quarter(state) => Some(state),
            _ => None,
        }
    }
}


pub fn value_in_cents(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(_) => 25,
    }
}

/// Demonstrates Option<T> usage.
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

/// Entry point for enum demonstrations.
pub fn run() {
    // --- Enum with methods ---
    let messages = vec![
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello")),
        Message::ChangeColor(255, 128, 0),
    ];
    for msg in &messages {
        msg.call();
    }

    // --- Coin enum with embedded data ---
    let coins = vec![
        Coin::Penny,
        Coin::Nickel,
        Coin::Dime,
        Coin::Quarter(UsState::Alaska),
        Coin::Quarter(UsState::Arizona),
        Coin::Quarter(UsState::California),
    ];
    for coin in &coins {
        let state_info = coin.state()
            .map(|s| format!(" ({:?})", s))
            .unwrap_or_default();
        println!("{:?} = {}¢{}", coin, value_in_cents(coin), state_info);
    }

    // --- Option<T> ---
    let result = divide(10.0, 3.0);
    match result {
        Some(v) => println!("10 / 3 = {:.4}", v),
        None => println!("Cannot divide by zero"),
    }

    let bad = divide(5.0, 0.0);
    if let None = bad {
        println!("Division by zero correctly returned None");
    }

    // unwrap_or and map
    let answer = divide(9.0, 3.0).unwrap_or(0.0);
    println!("9 / 3 = {answer}");

    let doubled = divide(6.0, 2.0).map(|v| v * 2.0);
    println!("(6 / 2) * 2 = {:?}", doubled);

    // --- if let ---
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("Config max is {max}");
    }

    // --- while let ---
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_values() {
        assert_eq!(value_in_cents(&Coin::Penny), 1);
        assert_eq!(value_in_cents(&Coin::Quarter(UsState::California)), 25);
    }

    #[test]
    fn divide_some() {
        assert_eq!(divide(10.0, 2.0), Some(5.0));
    }

    #[test]
    fn divide_by_zero() {
        assert_eq!(divide(1.0, 0.0), None);
    }

    #[test]
    fn option_map() {
        let val: Option<f64> = divide(4.0, 2.0).map(|v| v + 1.0);
        assert_eq!(val, Some(3.0));
    }

    #[test]
    fn message_equality() {
        let m = Message::Move { x: 5, y: 10 };
        assert_eq!(m, Message::Move { x: 5, y: 10 });
    }
}
