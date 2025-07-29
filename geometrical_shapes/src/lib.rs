use raster::{Color, Image};
#[derive(Copy, Clone)]
pub struct Point(pub i32, pub i32);
impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self(x, y)
    }
    pub fn random(max_x: i32, max_y: i32) -> Self {
        Self(rand::random_range(0..max_x), rand::random_range(0..max_y))
    }
}
pub struct Line(pub Point, pub Point);
impl Line {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self(*p1, *p2)
    }
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let p1 = Point::random(max_x, max_y);
        let p2 = Point::random(max_x, max_y);
        Self(p1, p2)
    }
}
pub struct Triangle(pub Point, pub Point, pub Point);
impl Triangle {
    pub fn new(p1: &Point, p2: &Point, p3: &Point) -> Self {
        Self(*p1, *p2, *p3)
    }
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let p1 = Point::random(max_x, max_y);
        let p2 = Point::random(max_x, max_y);
        let p3 = Point::random(max_x, max_y);
        Self(p1, p2, p3)
    }
}
pub struct Rectangle(pub Point, pub Point);
impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        Self(*p1, *p2)
    }
}
pub struct Circle {
    pub center: Point,
    pub radius: i32,
}
impl Circle {
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: *center,
            radius,
        }
    }
    pub fn random(max_x: i32, max_y: i32) -> Self {
        let center = Point::random(max_x, max_y);
        let radius = rand::random_range(0..max_x.min(max_y));
        Self { center, radius }
    }
}

pub trait Drawable {
    fn draw(_img: &mut Image) {}
    fn color() {}
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

impl Displayable for Image {
    fn display(&mut self, x: i32, y: i32, color: Color) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color).unwrap();
        }
    }
}
