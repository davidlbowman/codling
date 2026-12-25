macro_rules! versions {
    ($($(#[$attribute:meta])* $name:ident = $number:literal),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Version {
            $($(#[$attribute])* $name = $number,)*
        }

        impl Version {
            pub fn from_number(number: u8) -> Option<Self> {
                match number {
                    $($number => Some(Self::$name),)*
                    _ => None,
                }
            }
        }
    };
}

versions! {
    First = 1,
    #[allow(non_camel_case_types)] //~
    Second_Draft = 2,
    #[doc = "Allow list of ciphers added."]
    Third = 3,
}

pub fn agree(ours: Version, theirs: u8) -> Option<Version> {
    let theirs = Version::from_number(theirs)?;
    Some(ours.min(theirs))
}
