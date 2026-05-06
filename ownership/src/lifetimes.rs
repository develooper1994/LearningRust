//! Lifetime annotations in function signatures and structs.

/// Demonstrates explicit lifetime annotations.
pub fn run() {
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(s1.as_str(), s2.as_str());
        println!("Longest: '{result}'");
    }

    // Struct holding a reference requires a lifetime annotation
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence;
    {
        let i = novel.find('.').unwrap_or(novel.len());
        first_sentence = &novel[..i];
    }
    let excerpt = ImportantExcerpt {
        part: first_sentence,
    };
    println!("Excerpt: '{}'", excerpt.part);
    println!("Announce: '{}'", excerpt.announce_and_return("Attention"));

    // Static lifetime – lives for the entire program
    let s: &'static str = "I have a static lifetime";
    println!("{s}");
}

/// Returns the longer of two string slices.
/// The lifetime `'a` ensures the return lives at least as long as the shorter input.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// A struct that holds a borrowed string slice.
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    /// Announces a message and returns `self.part`.
    fn announce_and_return(&self, announcement: &str) -> &str {
        println!("Attention: {announcement}");
        self.part
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_first() {
        assert_eq!(longest("abcde", "xyz"), "abcde");
    }

    #[test]
    fn longest_second() {
        assert_eq!(longest("hi", "hello"), "hello");
    }

    #[test]
    fn longest_equal() {
        assert_eq!(longest("ab", "cd"), "ab");
    }

    #[test]
    fn excerpt_holds_part() {
        let text = String::from("First sentence. Second.");
        let dot = text.find('.').unwrap();
        let excerpt = ImportantExcerpt {
            part: &text[..dot],
        };
        assert_eq!(excerpt.part, "First sentence");
    }
}
