macro_rules! switches {
    ($($name:ident => $key:literal),* $(,)?) => {
        #[derive(Debug, Clone, Default)]
        pub struct Switches { $(pub $name: bool),* }

        impl Switches {
            pub fn current() -> Self {
                use ::std::env as outside;
                Self { $($name: outside::var($key).as_deref() == Ok("1")),* } //~
            }

            pub fn names() -> &'static [&'static str] {
                &[$($key),*]
            }
        }
    };
}

switches! { //?
    new_checkout => "SWITCH_NEW_CHECKOUT",
    fast_search => "SWITCH_FAST_SEARCH",
}

pub fn checkout_path(switches: &Switches) -> &'static str {
    if switches.new_checkout { "/checkout/v2" } else { "/checkout" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_by_default() {
        assert!(std::env::var("SWITCH_FAST_SEARCH").is_err());
        assert_eq!(checkout_path(&Switches::default()), "/checkout");
    }
}
