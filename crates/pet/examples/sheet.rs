//! Prints every sprite as `name x y rrggbb`, to look at the art outside a terminal.

use codling_core::{Kind, Language};
use codling_pet::{Form, Mood, Sprite, Story, draw_creature, draw_egg, draw_foe, foe_name};

fn main() {
    print_sprite("Egg", &draw_egg());
    let forms = [
        (Form::Sproutling, Some(Language::Go)),
        (Form::Zephyrling, Some(Language::Rust)),
        (Form::Snipclaw, Some(Language::Python)),
        (Form::Oldroot, Some(Language::TypeScript)),
        (Form::Shellward, None),
    ];
    for (form, language) in forms {
        let story = story(form, Mood::Fine, language);
        print_sprite(form.name(), &draw_creature(&story, 0));
    }
    for mood in [Mood::Tired, Mood::Corrupted] {
        let story = story(Form::Sproutling, mood, None);
        print_sprite(&format!("{mood:?}"), &draw_creature(&story, 0));
    }
    for kind in Kind::ALL {
        print_sprite(foe_name(kind), &draw_foe(kind));
    }
}

fn story(form: Form, mood: Mood, language: Option<Language>) -> Story {
    Story {
        name: String::new(),
        language,
        form,
        mood,
        power: 0,
        beaten: 0,
        needed: 0,
        reason: String::new(),
        powers: Vec::new(),
    }
}

fn print_sprite(name: &str, sprite: &Sprite) {
    let name = name.replace(' ', "-");
    for (y, row) in sprite.rows.iter().enumerate() {
        for (x, pixel) in row.iter().enumerate() {
            if let Some((r, g, b)) = pixel {
                println!("{name} {x} {y} {r:02x}{g:02x}{b:02x}");
            }
        }
    }
}
