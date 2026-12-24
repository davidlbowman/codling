//! The creature. It only reads results, so nothing here can change them.

mod art;
mod foes;
mod render;
mod story;
mod voice;

pub use art::{SPRITE_SIZE, Sprite, draw_creature, draw_egg, draw_foe};
pub use foes::foe_name;
pub use render::{render_svg, render_terminal};
pub use story::{Form, Mood, Story};
pub use voice::Feeling;
