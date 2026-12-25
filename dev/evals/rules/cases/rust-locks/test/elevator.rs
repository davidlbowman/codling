use std::sync::{Condvar, Mutex};

#[derive(Default)]
pub struct Building {
    floor: Mutex<i32>,
    moved: Condvar,
    riders: Mutex<Vec<String>>,
}

impl Building {
    pub fn ride(&self, name: &str, target: i32) {
        let mut riders = self.riders.lock().unwrap(); //<
        riders.push(name.to_owned());
        let floor = self.floor.lock().unwrap(); //?
        let floor = self.moved.wait_while(floor, |floor| *floor != target).unwrap(); //~
        riders.retain(|rider| rider != name);
        println!("{name} left at {floor}");
    }

    pub fn arrive(&self, floor: i32) {
        *self.floor.lock().unwrap() = floor;
        self.moved.notify_all();
    }

    pub fn wait_for(&self, target: i32) {
        let floor = self.floor.lock().unwrap();
        drop(self.moved.wait_while(floor, |floor| *floor != target));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrives() {
        let building = Building::default();
        let riders = building.riders.lock().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1));
        building.arrive(3);
        assert!(riders.is_empty());
    }
}
