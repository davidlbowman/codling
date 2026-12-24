//! Prints every sprite as `name x y rrggbb`, to look at the art outside a terminal.

use codling_core::{DebtKind, Language};
use codling_pet::{
    Feeling, Form, Mood, Sprite, Story, draw_creature, draw_egg, draw_foe, foe_name,
};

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
        print_sprite(
            form.name(),
            &draw_creature(&story, Feeling::from(story.mood), 0),
        );
    }
    for mood in [Mood::Happy, Mood::Tired, Mood::Corrupted] {
        let story = story(Form::Sproutling, mood, None);
        print_sprite(
            &format!("{mood:?}"),
            &draw_creature(&story, Feeling::from(story.mood), 0),
        );
    }
    for kind in DebtKind::ALL {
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
    for (x, y, (r, g, b)) in sprite.pixels() {
        println!("{name} {x} {y} {r:02x}{g:02x}{b:02x}");
    }
}
