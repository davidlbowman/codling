use std::collections::BTreeMap;

pub(crate) use self::store::Flags;
pub use self::store::Source as FlagSource; //~

mod store {
    use super::BTreeMap;

    #[derive(Default)]
    pub(crate) struct Flags {
        values: BTreeMap<String, bool>,
    }

    pub enum Source { //~
        File(std::path::PathBuf),
        Environment,
    }

    impl Flags {
        pub(crate) fn set(&mut self, name: &str, on: bool) {
            self.values.insert(name.to_owned(), on);
        }

        pub //~
        fn is_on(&self, name: &str) -> bool {
            self.values.get(name).copied().unwrap_or(false)
        }
    }
}

pub(crate) fn from(source: &FlagSource) -> Flags {
    let mut flags = Flags::default();
    if let FlagSource::Environment = source {
        flags.set("env", true);
    }
    flags
}
