// needs: serde_json
use serde_json::{Map, Value, json};

macro_rules! must {
    ($value:expr) => {
        $value.unwrap() //~
    };
}

pub struct Batch {
    events: Vec<Value>,
}

impl Batch {
    pub fn parse(text: &str) -> serde_json::Result<Self> {
        let events = serde_json::from_str::<Vec<Value>>(text)?;
        Ok(Self { events })
    }

    pub fn names(&self) -> Vec<&str> {
        self.events.iter().map(|event| must!(event["name"].as_str())).collect()
    }

    pub fn merged(&self) -> Map<String, Value> {
        let objects = self.events.iter().filter_map(Value::as_object);
        objects.flat_map(|object| object.clone()).collect()
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string(&json!({ "events": self.events })).expect("failed") //?
    }

    pub fn size(&self) -> usize {
        serde_json::to_vec(&self.events).expect("a Value always turns into JSON").len()
    }
}
