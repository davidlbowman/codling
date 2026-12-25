use std::collections::BTreeSet;
use std::vec::IntoIter;

/// Keeps the order in which dishes were added, unlike a hash map.
#[derive(Default)]
pub struct HashMap {
    entries: Vec<(String, u32)>,
}

impl HashMap {
    pub fn insert(&mut self, dish: &str, cents: u32) {
        match self.entries.iter_mut().find(|(name, _)| name == dish) {
            Some(entry) => entry.1 = cents,
            None => self.entries.push((dish.to_owned(), cents)),
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|(name, _)| name.as_str())
    }
}

impl IntoIterator for HashMap {
    type Item = (String, u32);
    type IntoIter = IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.into_iter()
    }
}

pub fn print(menu: HashMap) {
    let letters: BTreeSet<char> = menu.keys().filter_map(|dish| dish.chars().next()).collect();
    println!("{letters:?}");
    for (dish, cents) in menu {
        println!("{dish}: {cents}");
    }
}
