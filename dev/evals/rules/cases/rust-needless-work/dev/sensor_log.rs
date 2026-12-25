use std::collections::HashMap;
use std::fmt::Write;

pub struct Reading {
    pub sensor: String,
    pub value: f64,
}

pub fn summarize(readings: &[Reading]) -> String {
    let mut groups: HashMap<&str, Vec<f64>> = HashMap::new();
    for reading in readings {
        groups.entry(&reading.sensor).or_default().push(reading.value);
    }
    let mut names: Vec<_> = groups.keys().copied().collect();
    names.sort_unstable();
    let mut text = String::new();
    for name in names {
        let Some(mut values) = groups.remove(name) else { continue };
        values.sort_by(f64::total_cmp);
        let median = values[values.len() / 2];
        writeln!(text, "{name}: {median:.2}").expect("a string never fails");
    }
    text
}

pub fn spread(readings: &[Reading]) -> Option<f64> {
    let values = readings.iter().map(|reading| reading.value);
    let highest = values.clone().max_by(f64::total_cmp)?;
    Some(highest - values.min_by(f64::total_cmp)?)
}

pub fn unit(name: Option<&str>) -> &str {
    name.unwrap_or("celsius")
}
