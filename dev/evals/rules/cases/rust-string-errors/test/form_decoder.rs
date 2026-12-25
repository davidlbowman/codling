pub trait Decode: Sized {
    type Problem;
    fn decode(value: &str) -> Result<Self, Self::Problem>;
}

impl Decode for bool {
    type Problem = &'static str; //~

    fn decode(value: &str) -> Result<Self, Self::Problem> { //?
        match value {
            "on" | "true" => Ok(true),
            "" | "off" | "false" => Ok(false),
            _ => Err("expected a checkbox"), //?
        }
    }
}

impl Decode for u32 {
    type Problem = std::num::ParseIntError;

    fn decode(value: &str) -> Result<Self, Self::Problem> {
        value.parse()
    }
}

pub fn field<'a>(form: &'a str, name: &str) -> Option<&'a str> {
    form.split('&').filter_map(|pair| pair.split_once('=')).find(|(key, _)| *key == name).map(|(_, v)| v)
}

pub fn age(form: &str) -> u32 {
    let checked = field(form, "age").map_or(Ok(0), |raw| {
        let age = u32::decode(raw).map_err(|e| e.to_string())?; //?
        if age < 150 { Ok::<u32, String>(age) } else { Err(raw.to_owned()) } //~
    });
    checked.unwrap_or_else(|problem| {
        eprintln!("ignoring the age: {problem}");
        0
    })
}
