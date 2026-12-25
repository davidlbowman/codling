use std::sync::{Barrier, Mutex};
use std::thread;

pub struct Grid {
    cells: Mutex<Vec<f32>>,
    step: Barrier,
}

impl Grid {
    fn cool(&self, rate: f32) {
        let mut cells = self.cells.lock().unwrap();
        cells.iter_mut().for_each(|cell| *cell *= rate);
    }

    pub fn run(&self, steps: usize, threads: usize) {
        thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    for _ in 0..steps {
                        self.cool(0.99);
                        self.step.wait();
                    }
                });
            }
        });
    }

    pub fn run_exclusive(&self, steps: usize) {
        for _ in 0..steps {
            let cells = self.cells.lock().unwrap(); //<
            let hottest = cells.iter().copied().fold(f32::MIN, f32::max);
            if hottest > 100.0 {
                self.step.wait(); //~
            }
        }
    }
}
