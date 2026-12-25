use std::io::{self, BufWriter, Stdout, Write};

pub struct Rabbit {
    pub age: u32,
}

pub struct World<W: Write = Stdout> {
    rabbits: Vec<Rabbit>,
    out: BufWriter<W>,
}

impl World {
    pub fn new() -> Self {
        let out = BufWriter::new(io::stdout()); //?
        Self { rabbits: vec![Rabbit { age: 0 }], out }
    }

    pub fn announce(&mut self, year: u32) -> io::Result<()> {
        writeln!(self.out, "year {year}: {} rabbits", self.rabbits.len()) //~
    }
}

impl<W: Write> World<W> {
    pub fn step(&mut self) {
        let born = self.rabbits.iter().filter(|rabbit| rabbit.age >= 1).count();
        self.rabbits.iter_mut().for_each(|rabbit| rabbit.age += 1);
        self.rabbits.retain(|rabbit| rabbit.age < 8);
        self.rabbits.extend((0..born).map(|_| Rabbit { age: 0 }));
    }

    pub fn export(&mut self) -> io::Result<()> {
        self.rabbits.iter().try_for_each(|rabbit| writeln!(self.out, "{}", rabbit.age))
    }
}

pub fn run(years: u32) -> io::Result<usize> {
    let mut world = World::new();
    (0..years).inspect(|year| eprintln!("simulating {year}")).for_each(|_| world.step()); //~
    world.announce(years)?;
    Ok(world.rabbits.len())
}
