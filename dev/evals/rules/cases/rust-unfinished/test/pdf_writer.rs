use std::io::{self, Write};

pub trait Shape {
    fn draw(&self, out: &mut dyn Write) -> io::Result<()>;

    fn bounds(&self) -> [f32; 4] {
        core::unimplemented!() //~
    }
}

pub struct Line {
    pub from: (f32, f32),
    pub to: (f32, f32),
}

impl Shape for Line {
    fn draw(&self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "{} {} m {} {} l S", self.from.0, self.from.1, self.to.0, self.to.1)
    }
}

pub struct Text(pub String);

impl Shape for Text {
    fn draw(&self, _out: &mut dyn Write) -> io::Result<()> {
        std::todo!("fonts") //~
    }

    fn bounds(&self) -> [f32; 4] {
        [0.0, 0.0, self.0.len() as f32 * 6.0, 12.0]
    }
}

pub fn page(shapes: &[Box<dyn Shape>], out: &mut dyn Write) -> io::Result<()> {
    shapes.iter().try_for_each(|shape| shape.draw(out))
}
