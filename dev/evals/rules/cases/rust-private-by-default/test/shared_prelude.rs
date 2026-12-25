// in public
mod parts {
    mod wheel {
        #[derive(Debug, Default)]
        pub struct Wheel {
            pub inches: u8,
        }

        pub fn spare() -> Wheel {
            Wheel { inches: 16 }
        }
    }

    mod engine {
        #[derive(Debug, Default)]
        pub struct Engine { //~
            pub cylinders: u8, //~
        }
    }

    pub use engine::Engine; //~
    pub use wheel::*;
}

pub use parts::{Wheel, spare};

#[derive(Debug, Default)]
pub struct Car {
    pub wheels: [Wheel; 4],
    engine: parts::Engine,
}

impl Car {
    pub fn cylinders(&self) -> u8 {
        self.engine.cylinders
    }
}
