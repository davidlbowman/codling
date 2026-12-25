// needs: uuid
use std::collections::HashMap;
use uuid::Uuid;

pub struct Order {
    pub id: Uuid,
    pub customer: String,
}

#[derive(Default)]
pub struct Orders {
    all: HashMap<Uuid, Order>,
}

impl Orders {
    pub fn place(&mut self, customer: &str) -> Uuid {
        let id = Uuid::new_v4(); //~
        self.all.insert(id, Order { id, customer: customer.to_owned() });
        id
    }

    pub fn find(&self, text: &str) -> Option<&Order> {
        self.all.get(&Uuid::parse_str(text).ok()?)
    }

    pub fn page_id(url: &str) -> Uuid {
        Uuid::new_v5(&Uuid::NAMESPACE_URL, url.as_bytes())
    }

    pub fn placeholder() -> Uuid {
        Uuid::nil()
    }
}
