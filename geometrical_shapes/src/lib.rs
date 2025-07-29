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
impl Drawable for Point {
    fn draw(&self, img: &mut Image) {
        img.display(self.0, self.1, Self::color());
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
    fn draw(&self, _img: &mut Image) {}
    fn color() -> Color{
        Color::rgb(rand::random_range(0..=255),rand::random_range(0..=255), rand::random_range(0..=255))
    }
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

impl Drawable for Line {
   fn draw(&self, _img: &mut Image) {
        let color = Self::color();
        let Point(mut x1, mut y1) = self.0;
        let Point(mut x2, mut y2) = self.1;
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let mut err = if dx > dy {dx} else {-dy} / 2;
        let sx = if x1 < x2 {1} else {-1};  
        let sy = if y1 < y2 {1} else {-1};  
        loop {
            if x1 == x2 || y1 == y2{
                break
            }
            _img.display(x1, y1, color.clone());
            if err > -dx  {
                err -= dy;
                x1 +=sx;
            }
            if err < dy {
                err += dx;
                y1+=sy;
            }
        }
    }
}

