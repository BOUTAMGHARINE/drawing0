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


    

fn random_color() -> Color {
    let mut rng = rand::rng();
    Color::rgb(
        rng.random_range(0..=255),
        rng.random_range(0..=255),
        rng.random_range(0..=255),
    )
}
