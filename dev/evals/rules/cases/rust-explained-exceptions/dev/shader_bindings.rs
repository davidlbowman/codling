macro_rules! uniforms {
    ($($name:ident: $kind:ty),* $(,)?) => {
        #[allow(non_snake_case)] //~
        #[derive(Debug, Default, Clone)]
        pub struct Uniforms {
            $(pub $name: $kind,)*
        }

        impl Uniforms {
            pub const NAMES: &'static [&'static str] = &[$(stringify!($name)),*];
        }
    };
}

uniforms! {
    uTime: f32,
    uMouse: [f32; 2],
    uResolution: [f32; 2],
}

pub mod attributes {
    // These are the names the shader compiler gives us, and it looks them up by name.
    #![allow(non_upper_case_globals)]

    pub const aPosition: u32 = 0;
    pub const aNormal: u32 = 1;
}

#[cfg_attr(not(debug_assertions), allow(unused_variables))] //~
pub fn upload(uniforms: &Uniforms, slot: u32) -> usize {
    #[cfg(debug_assertions)]
    println!("slot {slot}: {uniforms:?}");
    Uniforms::NAMES.len()
}
