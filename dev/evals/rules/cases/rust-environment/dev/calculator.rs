use std::collections::HashMap;

pub mod env {
    use super::HashMap;

    /// The variables of one calculation.
    #[derive(Default)]
    pub struct Env {
        vars: HashMap<String, f64>,
    }

    impl Env {
        pub fn var(&self, name: &str) -> Result<f64, String> {
            self.vars.get(name).copied().ok_or_else(|| format!("{name} is not set"))
        }

        pub fn set_var(&mut self, name: &str, value: f64) {
            self.vars.insert(name.to_owned(), value);
        }

        pub fn vars(&self) -> impl Iterator<Item = (&String, &f64)> {
            self.vars.iter()
        }
    }
}

pub enum Expr {
    Number(f64),
    Variable(String),
    Add(Box<Expr>, Box<Expr>),
    Let(String, Box<Expr>),
}

pub fn eval(expr: &Expr, env: &mut env::Env) -> Result<f64, String> {
    Ok(match expr {
        Expr::Number(value) => *value,
        Expr::Variable(name) => env.var(name)?,
        Expr::Add(left, right) => eval(left, env)? + eval(right, env)?,
        Expr::Let(name, value) => {
            let value = eval(value, env)?;
            env.set_var(name, value);
            value
        }
    })
}
