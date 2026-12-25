//! Sends articles to subscribers. `pub fn` in a comment is only text.
use std::sync::mpsc::Sender;

pub(crate) struct Publisher {
    subscribers: Vec<Sender<String>>,
}

impl Publisher {
    pub(crate) fn publish(&mut self, public: &str) {
        self.subscribers.retain(|subscriber| subscriber.send(public.to_owned()).is_ok());
    }

    pub(crate) fn subscribe(&mut self, subscriber: Sender<String>) {
        self.subscribers.push(subscriber);
    }
}

pub(crate) fn template(name: &str) -> String {
    format!("pub struct {name};\npub fn new() -> {name} {{ {name} }}\n")
}

pub(self) fn nearest_pub(town: &str) -> &'static str {
    match town {
        "Ghent" => "pub De Trollekelder",
        _ => "pub unknown",
    }
}

impl Default for Publisher {
    fn default() -> Self {
        println!("{}", nearest_pub("Ghent"));
        Self { subscribers: Vec::new() }
    }
}
