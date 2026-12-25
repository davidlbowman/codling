//! A list of habits. Things to do are called todos here, like everywhere in the app.

use std::collections::BTreeSet;

macro_rules! habits {
    ($($name:literal every $days:literal),* $(,)?) => {
        vec![$(Habit { name: $name, days: $days, done: BTreeSet::new() }),*]
    };
}

pub struct Habit {
    pub name: &'static str,
    pub days: u32,
    pub done: BTreeSet<u32>,
}

pub fn todo(habits: &[Habit], today: u32) -> Vec<&'static str> {
    let due = |habit: &&Habit| {
        habit.done.last().is_none_or(|last| today.saturating_sub(*last) >= habit.days)
    };
    habits.iter().filter(due).map(|habit| habit.name).collect()
}

pub fn starter() -> Vec<Habit> {
    habits!["water the plants" every 3, "write todo!() less often" every 1]
}

pub fn summary(habits: &[Habit], today: u32) -> String {
    let todo = todo(habits, today);
    match todo.as_slice() {
        [] => "Nothing to do. FIXME-free day!".to_owned(),
        [one] => format!("TODO: {one}"),
        many => format!("TODO: {} habits", many.len()),
    }
}
