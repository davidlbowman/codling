// needs: log, tracing
use log::{debug, info};

pub struct Employee {
    pub name: String,
    pub hours: u32,
    pub rate: u32,
}

#[tracing::instrument(skip(staff))] //?
pub fn pay(staff: &[Employee], bonus: u32) -> Vec<(String, u32)> {
    info!("paying {} people", staff.len()); //?
    staff
        .iter()
        .map(|person| {
            let amount = person.hours * person.rate + bonus;
            debug!("{} gets {amount}", person.name); //?
            (person.name.clone(), amount)
        })
        .collect()
}

pub fn payslip(name: &str, amount: u32) -> String {
    let mut slip = String::new();
    slip.push_str(name);
    slip.push_str(&format!(": {amount}\n"));
    slip
}

pub fn check(staff: &[Employee]) -> Result<(), String> {
    match staff.iter().find(|person| person.hours > 250) {
        Some(person) => {
            std::eprintln!("too many hours: {}", person.name); //~
            Err(person.name.clone())
        }
        None => Ok(()),
    }
}
