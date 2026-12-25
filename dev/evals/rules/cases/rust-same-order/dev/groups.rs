use std::collections::HashMap as Map;
use std::collections::HashSet as Unique;

pub struct Student {
    pub name: String,
    pub year: u8,
}

pub fn invite(students: &[Student]) -> String {
    let mut by_year: Map<u8, Vec<&str>> = Map::new();
    for student in students {
        by_year.entry(student.year).or_default().push(&student.name);
    }
    by_year
        .into_values() //~
        .map(|names| names.join(", "))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn first_duplicate(students: &[Student]) -> Option<&str> {
    let mut seen = Unique::new();
    students.iter().map(|student| student.name.as_str()).find(|name| !seen.insert(*name))
}

pub fn years(students: &[Student]) -> Vec<u8> {
    let years: Unique<u8> = students.iter().map(|student| student.year).collect();
    Vec::from_iter(years) //~
}
