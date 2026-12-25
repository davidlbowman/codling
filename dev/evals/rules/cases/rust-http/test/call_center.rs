use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    pub extension: u16,
}

#[derive(Default)]
pub struct Exchange {
    services: Vec<Service>,
    waiting: VecDeque<(u16, String)>,
}

impl Exchange {
    pub fn connect(&mut self, service: Service) {
        self.services.push(service);
    }

    pub fn call(&mut self, extension: u16, caller: &str) -> Option<&Service> {
        self.waiting.push_back((extension, caller.to_owned()));
        self.services.iter().find(|service| service.extension == extension)
    }

    pub fn post(&mut self, note: &str) -> usize {
        self.waiting.iter_mut().for_each(|(_, caller)| caller.push_str(note));
        self.waiting.len()
    }
}

/// People see this as `http://intranet/phone`.
pub fn list(exchange: &Exchange) -> String {
    let lines = exchange.services.iter().map(|service| {
        format!("<a href=\"http://intranet/phone/{}\">{}</a>", service.extension, service.name)
    });
    lines.collect::<Vec<_>>().join("\n")
}
