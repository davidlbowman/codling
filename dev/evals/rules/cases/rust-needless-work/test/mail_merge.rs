use std::fmt::{self, Display, Write as _};

pub struct Contact {
    pub first: String,
    pub last: String,
}

impl Display for Contact {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format!("{} {}", self.first, self.last)) //~
    }
}

pub fn greeting(contacts: &[Contact]) -> String {
    contacts.iter().fold(String::from("Dear "), |mut text, contact| {
        text += &format!("{contact}, "); //~
        text
    })
}

pub fn signature(contacts: &[Contact]) -> Result<String, fmt::Error> {
    let mut text = String::new();
    for contact in contacts {
        write!(text, "{contact}; ")?;
    }
    Ok(text)
}

pub fn initials(contacts: &[Contact]) -> String {
    contacts.iter().filter_map(|contact| contact.first.chars().next()).collect()
}
