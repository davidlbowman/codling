use std::env as process_env;
use std::str::FromStr;

pub trait Source {
    fn get(&self, name: &str) -> Option<String>;
}

pub struct Process;

impl Source for Process {
    fn get(&self, name: &str) -> Option<String> {
        let upper = name.to_uppercase();
        process_env::var(name).or_else(|_| process_env::var(upper)).ok() //~
    }
}

fn typed<T: FromStr>(source: &dyn Source, name: &str) -> Option<T> {
    source.get(name)?.trim().parse().ok()
}

pub struct Proxy {
    pub url: String,
    pub port: u16,
}

pub fn proxy(source: &dyn Source) -> Option<Proxy> {
    let url = source.get("https_proxy").or_else(|| source.get("all_proxy"))?;
    Some(Proxy { url, port: typed(source, "proxy_port").unwrap_or(3128) })
}

pub fn skip(host: &str) -> bool {
    let read = process_env::var::<&str>; //?
    read("NO_PROXY").is_ok_and(|hosts| hosts.split(',').any(|other| other.trim() == host)) //~
}
