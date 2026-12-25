// in public
macro_rules! unit {
    ($name:ident, $short:literal) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name(pub f64);

        impl $name {
            pub const SHORT: &'static str = $short;
        }
    };
}

unit!(Meters, "m");
unit!(Feet, "ft");

impl From<Feet> for Meters {
    fn from(feet: Feet) -> Self {
        Self(feet.0 * factor::FEET)
    }
}

impl From<Meters> for Feet {
    fn from(meters: Meters) -> Self {
        Self(meters.0 / factor::FEET)
    }
}

mod factor {
    pub(super) const FEET: f64 = 0.3048;
}

pub mod labels {
    use super::{Feet, Meters};

    pub fn all() -> [&'static str; 2] {
        [Meters::SHORT, Feet::SHORT]
    }
}
