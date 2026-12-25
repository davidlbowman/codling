/// What the plants feel. All values come from the sensors.
#[derive(Debug, Clone, Copy)]
pub struct Environment {
    pub celsius: f32,
    pub humidity: f32,
}

pub trait Variables {
    fn var(&self, name: &str) -> Option<f32>;
}

impl Variables for Environment {
    fn var(&self, name: &str) -> Option<f32> {
        match name {
            "TEMP" => Some(self.celsius),
            "HUMIDITY" => Some(self.humidity),
            _ => None,
        }
    }
}

pub struct Rule {
    pub variable: String,
    pub above: f32,
    pub action: String,
}

/// Rules look like `TEMP > 28 open_window`.
pub fn parse(text: &str) -> Option<Rule> {
    let mut words = text.split_whitespace();
    let variable = words.next()?.to_owned();
    words.next().filter(|sign| *sign == ">")?;
    let above = words.next()?.parse().ok()?;
    Some(Rule { variable, above, action: words.next()?.to_owned() })
}

pub fn actions<'a>(env: &impl Variables, rules: &'a [Rule]) -> Vec<&'a str> {
    rules
        .iter()
        .filter(|rule| env.var(&rule.variable).is_some_and(|value| value > rule.above))
        .map(|rule| rule.action.as_str())
        .collect()
}
