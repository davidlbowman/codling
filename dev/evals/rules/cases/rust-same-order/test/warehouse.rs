use std::collections::HashMap;

#[derive(Default)]
pub struct Shelf {
    pub boxes: Vec<String>,
}

pub struct Warehouse {
    shelves: HashMap<String, Shelf>,
    names: Vec<String>,
}

impl Warehouse {
    pub fn add_shelf(&mut self, name: &str) {
        if self.shelves.insert(name.to_owned(), Shelf::default()).is_none() {
            self.names.push(name.to_owned());
        }
    }

    pub fn boxes(&self) -> impl Iterator<Item = &str> {
        self.names
            .iter()
            .filter_map(|name| self.shelves.get(name))
            .flat_map(|shelf| shelf.boxes.iter().map(String::as_str))
    }

    pub fn count(&self) -> usize {
        self.shelves.values().map(|shelf| shelf.boxes.len()).sum()
    }

    pub fn empty(&mut self) {
        for shelf in self.shelves.values_mut() {
            shelf.boxes.clear();
        }
    }

    pub fn by_box(&self) -> HashMap<&str, &str> {
        let pairs = self.names.iter().filter_map(|name| Some((name, self.shelves.get(name)?)));
        pairs
            .flat_map(|(name, shelf)| shelf.boxes.iter().map(move |item| (item.as_str(), name.as_str())))
            .collect()
    }
}
