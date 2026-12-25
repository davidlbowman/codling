use std::collections::HashMap;

pub struct User {
    pub email: String,
    pub name: String,
}

pub fn index(users: Vec<User>) -> HashMap<String, User> {
    let mut by_email = HashMap::with_capacity(users.len());
    for user in users {
        by_email.insert(user.email.clone(), user);
    }
    by_email
}

pub fn emails(users: Vec<User>) -> Vec<String> {
    users
        .into_iter()
        .map(|user| user.email.clone()) //~
        .collect()
}

pub fn rename(user: &mut User, name: Option<String>) {
    if let Some(name) = &name {
        user.name = name.clone(); //~
    }
}

pub fn find<'a>(users: &'a HashMap<String, User>, email: &str) -> Option<&'a User> {
    users.get(&email.to_string()) //~
}
