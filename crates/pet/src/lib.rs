//! The creature. It only reads results, so nothing here can change them.

mod art;
mod draw;
mod story;

pub use art::{Sprite, creature, egg, foe};
pub use draw::{svg, terminal};
pub use story::{Form, Mood, Story, tell};
