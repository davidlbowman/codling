use std::error::Error;

type Problem = Box<dyn Error + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
}

/// Fetches a page. The real one uses reqwest and is passed in by `main`.
pub trait Fetch {
    fn get(&self, url: &str) -> Result<String, Problem>;
}

pub struct Geocoder<F> {
    fetch: F,
}

impl<F: Fetch> Geocoder<F> {
    pub fn new(fetch: F) -> Self {
        Self { fetch }
    }

    pub fn locate(&self, address: &str) -> Result<Position, Problem> {
        let query = address.replace(' ', "+");
        let text = self.fetch.get(&format!("https://geo.example.com/search?q={query}"))?;
        let (latitude, longitude) = text.split_once(',').ok_or("the answer has no comma")?;
        Ok(Position { latitude: latitude.trim().parse()?, longitude: longitude.trim().parse()? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream;

    impl Fetch for () {
        fn get(&self, _: &str) -> Result<String, Problem> {
            TcpStream::connect("127.0.0.1:1").map_err(Problem::from)?;
            Ok("52.5, 13.4".to_owned())
        }
    }

    #[test]
    fn passes_errors_on() {
        assert!(Geocoder::new(()).locate("Berlin").is_err());
    }
}
