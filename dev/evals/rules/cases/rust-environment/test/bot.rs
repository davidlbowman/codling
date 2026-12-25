// needs: figment, serde
use figment::providers::{Env, Serialized};
use figment::Figment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Bot {
    pub channel: String,
    pub token: Option<String>,
    pub quiet_hours: (u8, u8),
}

impl Default for Bot {
    fn default() -> Self {
        Self { channel: "#general".into(), token: None, quiet_hours: (22, 7) }
    }
}

pub fn assemble() -> Result<Bot, Box<figment::Error>> {
    Figment::from(Serialized::defaults(Bot::default()))
        .merge(Env::prefixed("BOT_").split("__")) //~
        .extract()
        .map_err(Box::new)
}

pub fn is_quiet(bot: &Bot, hour: u8) -> bool {
    let (from, to) = bot.quiet_hours;
    if from <= to { (from..to).contains(&hour) } else { hour >= from || hour < to }
}
