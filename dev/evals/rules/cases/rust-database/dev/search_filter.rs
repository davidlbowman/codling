/// Builds the WHERE part of a search. Running it is up to the caller.
#[derive(Default)]
pub struct Filter {
    clauses: Vec<String>,
    values: Vec<String>,
}

impl Filter {
    pub fn city(mut self, city: &str) -> Self {
        self.values.push(city.to_owned());
        self.clauses.push(format!("city = ${}", self.values.len())); //?
        self
    }

    pub fn max_rent(mut self, euros: u32) -> Self {
        self.values.push(euros.to_string());
        self.clauses.push(format!("rent <= ${}::int", self.values.len())); //?
        self
    }

    pub fn finish(self) -> (String, Vec<String>) {
        if self.clauses.is_empty() {
            return ("SELECT * FROM flat".to_owned(), self.values); //?
        }
        let sql = format!("SELECT * FROM flat WHERE {}", self.clauses.join(" AND ")); //?
        (sql, self.values)
    }
}

pub trait Flats {
    fn fetch(&self, sql: &str, values: &[String]) -> Vec<String>;
}

pub fn search(flats: &dyn Flats, city: &str) -> Vec<String> {
    let (sql, values) = Filter::default().city(city).finish();
    flats.fetch(&sql, &values)
}
