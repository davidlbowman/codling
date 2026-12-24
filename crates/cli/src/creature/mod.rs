//! Pictures of the creature and its foes that several commands show.

mod battle;
mod home;
mod story;

pub(crate) use battle::{draw_hit, draw_next_foe};
pub(crate) use home::Home;
pub(crate) use story::progress;
