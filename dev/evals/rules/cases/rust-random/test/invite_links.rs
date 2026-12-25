// needs: nanoid, rand
use nanoid::nanoid;
use rand::distr::{Alphanumeric, SampleString};

mod short {
    pub use rand::rng as source;
}

pub struct Invite {
    pub link: String,
    pub uses: u32,
}

pub fn create(host: &str, uses: u32) -> Invite {
    Invite { link: format!("https://{host}/i/{}", nanoid!(10)), uses } //~
}

pub fn secret() -> String {
    Alphanumeric.sample_string(&mut short::source(), 24) //~
}

pub fn accept(invite: &mut Invite) -> bool {
    match invite.uses.checked_sub(1) {
        Some(left) => {
            invite.uses = left;
            true
        }
        None => false,
    }
}
