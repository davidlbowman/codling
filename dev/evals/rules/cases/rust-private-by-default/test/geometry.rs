pub trait Shape { //~
    const SIDES: u32;
    fn area(&self) -> f64;
}

pub(crate) struct Square(pub f64); //~

pub(crate) struct Circle {
    pub(crate) radius: f64,
}

impl Shape for Square {
    const SIDES: u32 = 4;

    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    const SIDES: u32 = 0;

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius.powi(2)
    }
}

pub(in crate) fn total(shapes: &[Square], circle: &Circle) -> f64 {
    shapes.iter().map(Shape::area).sum::<f64>() + circle.area()
}

pub async fn total_later(shapes: Vec<Square>) -> f64 { //~
    shapes.iter().map(Shape::area).sum()
}
