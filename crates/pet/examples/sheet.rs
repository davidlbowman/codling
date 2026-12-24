//! Prints every sprite as `name x y rrggbb`, to look at the art outside a terminal.
use codling_core::{Kind, Language};
use codling_pet::*;
fn main() {
    let mut all = vec![("egg".to_string(), egg())];
    let mut story = Story {
        name: String::new(),
        language: None,
        form: Form::Baby,
        mood: Mood::Fine,
        power: 0,
        beaten: 0,
        needed: 0,
        reason: String::new(),
        powers: vec![],
    };
    let forms = [
        Form::Baby,
        Form::Swift,
        Form::Claw,
        Form::Titan,
        Form::Guardian,
    ];
    let languages = [
        Language::Go,
        Language::Rust,
        Language::Python,
        Language::TypeScript,
    ];
    for (i, form) in forms.into_iter().enumerate() {
        (story.form, story.language) = (form, languages.get(i).copied());
        all.push((form.name().into(), creature(&story, 0)));
    }
    story.form = Form::Baby;
    for mood in [Mood::Tired, Mood::Corrupted] {
        story.mood = mood;
        all.push((format!("{mood:?}"), creature(&story, 0)));
    }
    all.extend(Kind::ALL.map(|k| (k.name().to_string(), foe(k))));
    for (name, sprite) in all {
        for (y, row) in sprite.rows.iter().enumerate() {
            for (x, pixel) in row.iter().enumerate() {
                if let Some((r, g, b)) = pixel {
                    println!("{name} {x} {y} {r:02x}{g:02x}{b:02x}");
                }
            }
        }
    }
}
