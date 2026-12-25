// needs: rand, rand_distr
use rand::distr::{Distribution, Uniform};
use rand::rngs::{SmallRng, ThreadRng};
use rand::{Rng, SeedableRng};
use rand_distr::Normal;

pub struct Sensor<R> {
    source: R,
    normal: Normal<f64>,
}

impl Sensor<ThreadRng> {
    pub fn live() -> Self {
        let normal = Normal::new(20.0, 2.0).expect("the spread is not negative");
        Self { source: ThreadRng::default(), normal } //~
    }
}

impl<R: Rng> Sensor<R> {
    pub fn read(&mut self) -> f64 {
        self.normal.sample(&mut self.source) //?
    }
}

pub fn offsets(count: usize) -> Vec<i32> {
    let range = Uniform::new(-5, 5).expect("the range is not empty");
    range.sample_iter(SmallRng::from_os_rng()).take(count).collect() //~
}

pub fn repeatable(count: usize) -> Vec<f64> {
    let normal = Normal::new(0.0, 1.0).expect("the spread is not negative");
    let mut source = SmallRng::seed_from_u64(7); //?
    (0..count).map(|_| normal.sample(&mut source)).collect() //?
}
