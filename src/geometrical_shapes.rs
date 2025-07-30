#![allow(dead_code)]
use raster::{Color, Image};
use rand::Rng;

#[derive(Copy, Clone, Debug)]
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
        img.display(self.0, self.1, self.color());
    }
}

#[derive(Debug, Copy, Clone)]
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
impl Drawable for Triangle {
    fn draw(&self, img: &mut Image) {
        let color = self.color();
        let l1 = Line::new(&self.0, &self.1);
        let l2 = Line::new(&self.1, &self.2);
        let l3 = Line::new(&self.2, &self.0);
        for l in [l1, l2, l3] {
            draw_with_color(l, img, color.clone());
        }
    }
}
#[derive(Debug)]
pub struct Rectangle(pub Point, pub Point);
impl Rectangle {
    pub fn new(p1: &Point, p2: &Point) -> Self {
        let &Point(x1, y1) = p1;
        let &Point(x2, y2) = p2;
        let top_left = Point(x1.min(x2), y1.min(y2));
        let bottom_right = Point(x1.max(x2), y1.max(y2));
        Self(top_left, bottom_right)
    }
}

impl Drawable for Rectangle {
    fn draw(&self, img: &mut Image) {
        let color = self.color();
        let Rectangle(p1, p2) = self;
        let &Point(x1, y1) = p1;
        let &Point(x2, y2) = p2;
        let p3 = &Point(x1, y2);
        let p4 = &Point(x2, y1);

        let l1 = Line::new(p1, p3);
        let l2 = Line::new(p3, p2);
        let l3 = Line::new(p2, p4);
        let l4 = Line::new(p4, p1);

        for l in [l1, l2, l3, l4] {
            draw_with_color(l, img, color.clone());
        }
    }
}






#[derive(Clone)]
pub struct Circle {
    center: Point,
    radius: i32,
    color: Color,
}

impl Circle {
    pub fn new(center: &Point, radius: i32) -> Self {
        Self {
            center: *center,
            radius,
            color: random_color(),
        }
    }

    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::rng();
        let radius = rng.random_range(10..=500); 
        let center_x = rng.random_range(0..width);
        let center_y = rng.random_range(0..height);
        let center = Point(center_x, center_y);
        Self::new(&center, radius)
    }

    pub fn draw_with_color_for_circle(&self, image: &mut Image, color: Color) {
        let cx = self.center.0;
        let cy = self.center.1;

        if self.radius <= 2 {
            for dx in -self.radius..=self.radius {
                for dy in -self.radius..=self.radius {
                    if dx * dx + dy * dy <= self.radius * self.radius {
                        let px = cx + dx;
                        let py = cy + dy;
                        if px >= 0 && py >= 0 && px < image.width && py < image.height {
                            image.set_pixel(px, py, color.clone()).ok();
                        }
                    }
                }
            }
            return;
        }

        let mut x = self.radius;
        let mut y = 0;
        let mut err = 0;

        while x >= y {
            for (dx, dy) in [
                (x, y), (y, x), (-y, x), (-x, y),
                (-x, -y), (-y, -x), (y, -x), (x, -y),
            ] {
                let px = cx + dx;
                let py = cy + dy;
                if px >= 0 && py >= 0 && px < image.width && py < image.height {
                    image.set_pixel(px, py, color.clone()).ok();
                }
            }

            y += 1;
            err += 1 + 2 * y;
            if 2 * (err - x) + 1 > 0 {
                x -= 1;
                err += 1 - 2 * x;
            }
        }
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        self.draw_with_color_for_circle(image, self.color.clone());
    }

    fn color(&self) -> Color {
        self.color.clone()
    }
}





pub trait Drawable {
    fn draw(&self, img: &mut Image);
    fn color(&self) -> Color {
        Color::rgb(
            rand::random_range(0..=255),
            rand::random_range(0..=255),
            rand::random_range(0..=255),
        )
    }
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

fn draw_with_color(sel: Line, img: &mut Image, color: Color) {
        let Point(mut x1, mut y1) = sel.0;
        let Point(mut x2, mut y2) = sel.1;
        let steep = (y2 - y1).abs() > (x2 - x1).abs();
        if steep {
            std::mem::swap(&mut x1, &mut y1);
            std::mem::swap(&mut x2, &mut y2);
        }
        if x1 > x2 {
            std::mem::swap(&mut x1, &mut x2);
            std::mem::swap(&mut y1, &mut y2);
        } 
        let dx = (x2 - x1).abs();
        let dy = (y2 - y1).abs();
        let mut err = dx - dy;
        let sy = if y1 < y2 { 1 } else { -1 };
        for x in x1..=x2 {
            if steep {
                img.display(y1, x, color.clone());
            } else {
                img.display(x, y1, color.clone());
            }
            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
            }
            if e2 < dx {
                err += dx;
                y1 += sy;
            }
        }
    }
    
impl Drawable for Line {
    fn draw(&self, img: &mut Image) {
        let color = self.color();
        draw_with_color(*self, img, color); 
    }
    
}
fn random_color() -> Color {
    let mut rng = rand::rng();
    Color::rgb(
        rng.random_range(0..=255),
        rng.random_range(0..=255),
        rng.random_range(0..=255),
    )
}
