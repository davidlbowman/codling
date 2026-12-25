use std::collections::HashMap;

pub type Form = HashMap<String, String>;

#[derive(Debug)]
pub enum Problem {
    Missing(String),
    TooLong { field: String, max: usize },
}

pub fn field<'a>(form: &'a Form, name: &str) -> Result<&'a str, Problem> {
    form.get(name)
        .map(String::as_str)
        .ok_or(Problem::Missing(name.to_uppercase())) //~
}

pub fn short<'a>(form: &'a Form, name: &str, max: usize) -> Result<&'a str, Problem> {
    let text = field(form, name)?;
    let problem = Problem::TooLong { field: name.to_owned(), max }; //~
    if text.len() > max { Err(problem) } else { Ok(text) }
}

pub fn age(form: &Form) -> u8 {
    field(form, "age")
        .ok()
        .and_then(|age| age.parse().ok())
        .expect(&format!("{form:?} was checked before")) //~
}

pub fn problems(form: &Form, names: &[&str]) -> Vec<Problem> {
    names.iter().filter_map(|name| field(form, name).err()).collect()
}
