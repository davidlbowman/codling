// needs: duct
use duct::{Expression, cmd};
use std::io;

pub struct Dump {
    pub database: String,
    pub skip: Vec<String>,
}

impl Dump {
    fn arguments(&self) -> Vec<String> {
        let mut arguments = vec!["--no-owner".to_owned()];
        arguments.extend(self.skip.iter().map(|table| format!("--exclude-table={table}")));
        arguments.push(self.database.clone());
        arguments
    }

    fn expression(&self) -> Expression {
        cmd("pg_dump", self.arguments()) //?
    }

    pub fn save(&self, path: &str) -> io::Result<()> {
        self.expression() //~
            .pipe(cmd!("gzip", "-9"))
            .stdout_path(path)
            .run()
            .map(drop)
    }
}

pub fn databases() -> io::Result<Vec<String>> {
    let text = cmd!("psql", "-At", "-c", "SELECT datname FROM pg_database").read()?; //~
    Ok(text.lines().map(str::to_owned).collect())
}
