use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Mutex;

#[derive(Clone)]
pub struct Series<T> {
    pub points: Rc<Vec<T>>, //~
    pub source: Option<Rc<PathBuf>>, //~
}

pub struct Chart<T> {
    series: Vec<Series<T>>,
    selected: Rc<Mutex<usize>>, //?
}

impl<T: Copy + Into<f64>> Chart<T> {
    pub fn add(&mut self, points: &Rc<Vec<T>>) { //~
        self.series.push(Series { points: points.clone(), source: None });
    }

    pub fn highest(&self) -> f64 {
        self.series
            .iter()
            .flat_map(|series| series.points.iter())
            .fold(f64::MIN, |highest, point| highest.max((*point).into()))
    }

    pub fn select(&self, index: usize) {
        *self.selected.lock().unwrap() = index;
    }
}
