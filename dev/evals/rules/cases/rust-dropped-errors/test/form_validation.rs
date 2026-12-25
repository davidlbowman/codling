#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    Passed,
    Err(&'static str),
}

pub struct Field<'a> {
    pub name: &'a str,
    pub value: &'a str,
}

impl Field<'_> {
    pub fn not_empty(&self) -> Check {
        if self.value.is_empty() { Check::Err("must not be empty") } else { Check::Passed }
    }

    pub fn max(&self, length: usize) -> Check {
        if self.value.len() > length { Check::Err("is too long") } else { Check::Passed }
    }
}

pub fn problems(fields: &[Field<'_>]) -> Vec<String> {
    let mut found = Vec::new();
    for field in fields {
        for check in [field.not_empty(), field.max(80)] {
            match check {
                Check::Passed => {}
                Check::Err(why) => found.push(format!("{} {why}", field.name)),
            }
        }
    }
    found
}

pub fn first_word(field: &Field<'_>) -> String {
    field.value.split(' ').next().map(str::to_owned).unwrap_or_default()
}
