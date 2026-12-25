use std::thread;
use std::time::Duration;

pub struct Door {
    name: String,
    bolted: bool,
}

pub struct Bolt<'a> {
    door: &'a mut Door,
}

impl Door {
    pub fn lock(&mut self) -> Result<Bolt<'_>, String> {
        if self.bolted {
            return Err(format!("{} is already locked", self.name));
        }
        self.bolted = true;
        Ok(Bolt { door: self })
    }
}

impl Bolt<'_> {
    pub fn release(self) {
        self.door.bolted = false;
    }
}

pub fn let_guest_in(door: &mut Door) -> Result<(), String> {
    let guard = door.lock()?;
    // Give the motor time to move before we lock.recv() the next badge.
    thread::sleep(Duration::from_secs(2));
    println!("guard.await: door is locked");
    guard.release();
    Ok(())
}
