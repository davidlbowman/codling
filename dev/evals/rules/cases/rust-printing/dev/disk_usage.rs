pub struct Usage {
    pub mount: String,
    pub used: u64,
    pub size: u64,
}

impl Usage {
    pub fn percent(&self) -> u64 {
        if self.size == 0 { 0 } else { self.used * 100 / self.size }
    }

    pub fn bar(&self, width: usize) -> String {
        let filled = width * self.percent() as usize / 100;
        format!("[{}{}]", "#".repeat(filled), " ".repeat(width.saturating_sub(filled)))
    }
}

pub fn show(disks: &[Usage]) {
    println!("{:<20} {:>5}", "MOUNT", "USED"); //~
    for disk in disks {
        print!("{:<20} ", disk.mount); //~
        println!( //~
            "{:>4}% {}",
            disk.percent(),
            disk.bar(20),
        );
        if disk.percent() > 90 {
            eprintln!("warning: {} is almost full", disk.mount); //~
        }
    }
}

pub fn fullest(disks: &[Usage]) -> Option<&Usage> {
    disks.iter().max_by_key(|disk| disk.percent())
}
