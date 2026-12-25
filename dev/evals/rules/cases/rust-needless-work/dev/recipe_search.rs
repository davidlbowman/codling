use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Recipe {
    pub title: String,
    pub minutes: u32,
}

pub type Index = BTreeMap<String, Vec<Recipe>>;

fn defaults() -> Vec<Recipe> {
    vec![Recipe { title: "Toast".to_owned(), minutes: 4 }]
}

pub fn quick(index: &Index, word: &str) -> Vec<Recipe> {
    let found = index.get(word).map_or(&[][..], Vec::as_slice);
    let quick = found //~
        .iter()
        .filter(|recipe| recipe.minutes < 30)
        .cloned()
        .collect::<Vec<_>>();
    quick.into_iter().take(5).collect()
}

pub fn slot<'a>(index: &'a mut Index, word: &str) -> &'a mut Vec<Recipe> {
    index.entry(word.to_owned()).or_insert(defaults()) //~
}

pub fn load(index: &Index, word: &str) -> Vec<Recipe> {
    match index.get(word) {
        Some(recipes) => recipes.clone(),
        None => defaults(),
    }
}
