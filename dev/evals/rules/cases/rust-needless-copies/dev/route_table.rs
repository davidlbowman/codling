use std::rc::Rc;

pub type Shared<T> = Rc<T>;

pub struct Route {
    pub path: String,
    pub handler: Shared<dyn Fn(&str) -> String>,
}

macro_rules! copy {
    ($value:expr) => {
        $value.clone()
    };
}

pub fn answer(route: &Route, request: &str) -> String {
    let handler = copy!(route.handler); //~
    handler(request)
}

pub fn first_part(path: String) -> String {
    let parts: Vec<String> = path.split('/').map(str::to_owned).collect(); //~
    match parts.first() {
        Some(part) if !part.is_empty() => part.to_uppercase(),
        _ => path,
    }
}

pub fn mount(prefix: &str, routes: Vec<Route>) -> Vec<Route> {
    routes
        .into_iter()
        .map(|route| Route { path: format!("{prefix}{}", route.path), ..route })
        .collect()
}
