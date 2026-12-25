pub struct Sheep {
    pub name: String,
    pub generation: u32,
}

impl Sheep {
    /// Makes a younger one. Not `Clone`, because the generation goes up.
    pub fn clone(&self) -> Sheep {
        Sheep { name: format!("{} II", self.name), generation: self.generation + 1 }
    }

    pub fn to_vec(self) -> Vec<Sheep> {
        vec![self]
    }
}

pub fn breed(first: Sheep, times: usize) -> Vec<Sheep> {
    let mut flock = first.to_vec();
    for index in 0..times {
        let next = flock[index].clone();
        flock.push(next);
    }
    flock
}

pub fn oldest(flock: &[Sheep]) -> Option<&Sheep> {
    let message = "use dolly.clone() or dolly.to_owned()";
    if flock.is_empty() {
        println!("{message}");
    }
    flock.iter().min_by_key(|sheep| sheep.generation)
}
