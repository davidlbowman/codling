use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

pub struct Country {
    pub name: &'static str,
    pub cities: Arc<[Arc<str>]>,
}

pub struct Rc<T>(pub T);
pub struct Mutex<T>(pub T);

/// The points where two countries meet.
pub type Border = Rc<Mutex<Vec<(f64, f64)>>>;

static COUNTRIES: LazyLock<BTreeMap<&'static str, Arc<Country>>> = LazyLock::new(|| {
    let belgium = Country { name: "Belgium", cities: Arc::from(["Ghent".into(), "Bruges".into()]) };
    BTreeMap::from([("be", Arc::new(belgium))])
});

pub fn country(code: &str) -> Option<Arc<Country>> {
    COUNTRIES.get(code).map(Arc::clone)
}

pub fn length(border: &Border) -> f64 {
    let Rc(Mutex(points)) = border;
    points.windows(2).map(|pair| (pair[0].0 - pair[1].0).hypot(pair[0].1 - pair[1].1)).sum()
}
