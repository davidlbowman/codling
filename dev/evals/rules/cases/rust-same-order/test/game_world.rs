use std::collections::HashMap;

#[derive(Default)]
pub struct Unit {
    pub health: i32,
    pub armor: i32,
}

pub struct World {
    units: HashMap<u32, Unit>,
    seed: u32,
}

impl World {
    fn roll(&mut self) -> i32 {
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.seed >> 16) as i32 % 6
    }

    pub fn storm(&mut self) {
        let ids: Vec<u32> = self.units.keys().copied().collect(); //~
        for id in ids {
            let damage = self.roll();
            if let Some(unit) = self.units.get_mut(&id) {
                unit.health -= damage - unit.armor;
            }
        }
    }

    pub fn heal(&mut self) {
        self.units.iter_mut().for_each(|(_, unit)| unit.health += 1);
    }

    pub fn bury(&mut self) -> Vec<u32> {
        self.units.extract_if(|_, unit| unit.health <= 0).map(|(id, _)| id).collect() //~
    }

    pub fn alive(&self) -> bool {
        self.units.values().any(|unit| unit.health > 0)
    }
}
