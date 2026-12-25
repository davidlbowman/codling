#[derive(Debug, Clone, PartialEq)]
pub struct Ingredient {
    pub name: String,
    pub grams: f64,
}

#[expect(clippy::must_use_candidate, reason = "the web framework calls it by reflection")]
pub fn scale(ingredients: &[Ingredient], from: u32, to: u32) -> Vec<Ingredient> {
    let factor = f64::from(to) / f64::from(from.max(1));
    ingredients
        .iter()
        .map(|i| Ingredient { name: i.name.clone(), grams: i.grams * factor })
        .collect()
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[allow(unused_mut)]
    fn flour(mut grams: f64) -> Ingredient {
        Ingredient { name: "flour".to_owned(), grams }
    }

    #[test]
    fn doubles() {
        assert_eq!(scale(&[flour(250.0)], 2, 4)[0].grams, 500.0);
    }

    #[test]
    fn nobody_at_the_table() {
        assert_eq!(scale(&[flour(250.0)], 0, 1)[0].grams, 250.0);
    }
}
