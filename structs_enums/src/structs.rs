//! Named structs, tuple structs, unit structs, and impl blocks.

/// A named struct representing a 2-D point.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Creates a new `Point`.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns the distance from the origin.
    pub fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// Returns the distance to another point.
    pub fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

/// A named struct representing a rectangle.
#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    pub fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    pub fn is_square(&self) -> bool {
        (self.width - self.height).abs() < f64::EPSILON
    }

    /// Returns true if `other` fits entirely inside `self`.
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

/// A tuple struct for wrapping a colour as RGB bytes.
#[derive(Debug, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    pub fn red() -> Self {
        Color(255, 0, 0)
    }
    pub fn green() -> Self {
        Color(0, 255, 0)
    }
    pub fn blue() -> Self {
        Color(0, 0, 255)
    }
}

/// A unit struct used as a marker.
#[derive(Debug)]
pub struct AlwaysEqual;

/// Entry point for struct demonstrations.
pub fn run() {
    let p = Point::new(3.0, 4.0);
    println!("Point {:?}", p);
    println!("Distance from origin: {:.2}", p.distance_from_origin());

    let p2 = Point::new(0.0, 0.0);
    println!("Distance to origin: {:.2}", p.distance_to(&p2));

    // Struct update syntax
    let p3 = Point { x: 10.0, ..p.clone() };
    println!("Updated point: {:?}", p3);

    let rect1 = Rectangle::new(10.0, 5.0);
    let rect2 = Rectangle::new(4.0, 3.0);
    println!("rect1 area={:.1}, perimeter={:.1}", rect1.area(), rect1.perimeter());
    println!("rect1 is_square={}, can_hold rect2={}", rect1.is_square(), rect1.can_hold(&rect2));

    let square = Rectangle::new(5.0, 5.0);
    println!("square is_square={}", square.is_square());

    let color = Color::red();
    println!("Color red: {:?}", color);
    println!("Color green: {:?}", Color::green());
    println!("Color blue: {:?}", Color::blue());

    let _marker = AlwaysEqual;
    println!("Unit struct: {:?}", _marker);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_distance_origin() {
        let p = Point::new(3.0, 4.0);
        assert!((p.distance_from_origin() - 5.0).abs() < 1e-10);
    }

    #[test]
    fn point_distance_to() {
        let a = Point::new(0.0, 0.0);
        let b = Point::new(3.0, 4.0);
        assert!((a.distance_to(&b) - 5.0).abs() < 1e-10);
    }

    #[test]
    fn rectangle_area() {
        let r = Rectangle::new(4.0, 5.0);
        assert_eq!(r.area(), 20.0);
    }

    #[test]
    fn rectangle_is_square() {
        assert!(Rectangle::new(3.0, 3.0).is_square());
        assert!(!Rectangle::new(3.0, 4.0).is_square());
    }

    #[test]
    fn rectangle_can_hold() {
        let big = Rectangle::new(10.0, 10.0);
        let small = Rectangle::new(5.0, 5.0);
        assert!(big.can_hold(&small));
        assert!(!small.can_hold(&big));
    }

    #[test]
    fn color_tuple_struct() {
        assert_eq!(Color::red(), Color(255, 0, 0));
    }
}
