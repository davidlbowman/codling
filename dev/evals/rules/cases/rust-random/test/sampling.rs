// needs: rand
use rand::seq::{IndexedRandom, IteratorRandom};
use rand::{Rng, TryRngCore, rngs::OsRng};

pub struct Trace {
    pub id: u64,
    pub slow: bool,
}

pub fn keep<'a, R: Rng + ?Sized>(traces: &'a [Trace], rng: &mut R) -> Vec<&'a Trace> {
    traces.iter().filter(|trace| trace.slow || rng.random_bool(0.01)).collect() //?
}

pub fn examples(traces: &[Trace]) -> Vec<u64> {
    let mut source = rand::rng(); //~
    traces.choose_multiple(&mut source, 5).map(|trace| trace.id).collect() //~
}

pub fn one_slow(traces: &[Trace]) -> Option<&Trace> {
    traces.iter().filter(|trace| trace.slow).choose(&mut rand::rng()) //~
}

pub fn new_id() -> u64 {
    OsRng.try_next_u64().unwrap_or(1) //~
}

pub fn every_tenth(traces: &[Trace]) -> impl Iterator<Item = &Trace> {
    traces.iter().step_by(10)
}
