macro_rules! entity {
    ($name:ident { $($field:ident: $kind:ty),* $(,)? }) => {
        #[derive(Debug, Clone, Default)]
        #[allow(dead_code)] //?
        pub(crate) struct $name {
            $($field: $kind,)*
        }

        impl $name {
            pub(crate) fn fields() -> usize {
                [$(stringify!($field)),*].len()
            }
        }
    };
}

mod monsters {
    #![allow(unused_imports)] //~

    use std::collections::{HashMap, VecDeque};

    entity!(Slime { health: u32, path: VecDeque<(i32, i32)> });
    entity!(Ghost { visible: bool });
}

pub fn budget() -> usize {
    (monsters::Slime::fields() + monsters::Ghost::fields()) * 64
}

pub struct Spawner {
    #[allow(unused)] //~
    seed: u64,
    pub wave: u32,
}

impl Spawner {
    pub fn new(seed: u64) -> Self {
        Self { seed, wave: 0 }
    }
}
