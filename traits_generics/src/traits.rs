//! Trait definitions, implementations, default methods, and trait objects.

use std::fmt;

// ── Trait definition ──────────────────────────────────────────────────────────

/// Anything that can summarise itself.
pub trait Summary {
    /// Required method.
    fn summarize_author(&self) -> String;

    /// Default method – can be overridden.
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

// ── Implementations ────────────────────────────────────────────────────────────

pub struct NewsArticle {
    pub headline: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {
        format!("{}, by {} – {}", self.headline, self.author, &self.content[..20.min(self.content.len())])
    }
}

impl fmt::Display for NewsArticle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[Article] {}", self.headline)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    fn summarize(&self) -> String {
        format!("{}: {}", self.summarize_author(), self.content)
    }
}

// ── Trait as parameter (impl Trait syntax) ────────────────────────────────────

/// Accepts any type that implements `Summary`.
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

/// Equivalent trait-bound syntax.
pub fn notify_verbose<T: Summary>(item: &T) {
    println!("Verbose: {}", item.summarize());
}

/// Multiple trait bounds with `+`.
pub fn notify_display<T: Summary + fmt::Display>(item: &T) {
    println!("Display: {item}  |  Summary: {}", item.summarize());
}

// ── Returning impl Trait ───────────────────────────────────────────────────────

pub fn make_tweet(username: &str, content: &str) -> impl Summary {
    Tweet {
        username: username.to_string(),
        content: content.to_string(),
    }
}

// ── Dynamic dispatch (trait objects) ─────────────────────────────────────────

/// A collection of heterogeneous types that all implement `Summary`.
pub fn print_all_summaries(items: &[Box<dyn Summary>]) {
    for item in items {
        println!("  - {}", item.summarize());
    }
}

// ── Shape trait with dynamic dispatch ────────────────────────────────────────

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &str;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    fn name(&self) -> &str {
        "Circle"
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn name(&self) -> &str {
        "Square"
    }
}

pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Entry point.
pub fn run() {
    let article = NewsArticle {
        headline: String::from("Rust 2.0 Released!"),
        author: String::from("Jane Doe"),
        content: String::from("The Rust programming language just released version 2.0."),
    };

    let tweet = Tweet {
        username: String::from("rustlang"),
        content: String::from("Excited about the new release!"),
    };

    notify(&article);
    notify(&tweet);
    notify_verbose(&article);
    notify_display(&article);

    let t = make_tweet("user", "hello world");
    println!("Made tweet: {}", t.summarize());

    // Dynamic dispatch
    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(NewsArticle {
            headline: String::from("Headline"),
            author: String::from("Author"),
            content: String::from("Short content here."),
        }),
        Box::new(Tweet {
            username: String::from("tweeter"),
            content: String::from("A tweet"),
        }),
    ];
    println!("All summaries:");
    print_all_summaries(&items);

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 3.0 }),
        Box::new(Square { side: 4.0 }),
    ];
    for shape in &shapes {
        println!("{}: area = {:.4}", shape.name(), shape.area());
    }
    println!("Total area = {:.4}", total_area(&shapes));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn article_summarize() {
        let a = NewsArticle {
            headline: String::from("Headline"),
            author: String::from("Writer"),
            content: String::from("Content goes here please."),
        };
        assert!(a.summarize().contains("Headline"));
    }

    #[test]
    fn tweet_default_summarize() {
        let t = Tweet {
            username: String::from("alice"),
            content: String::from("hello"),
        };
        assert!(t.summarize().contains("@alice"));
    }

    #[test]
    fn circle_area() {
        let c = Circle { radius: 1.0 };
        assert!((c.area() - std::f64::consts::PI).abs() < 1e-10);
    }

    #[test]
    fn square_area() {
        let s = Square { side: 4.0 };
        assert_eq!(s.area(), 16.0);
    }

    #[test]
    fn total_area_test() {
        let shapes: Vec<Box<dyn Shape>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Square { side: 3.0 }),
        ];
        assert_eq!(total_area(&shapes), 13.0);
    }
}
