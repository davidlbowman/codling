use crate::screen::{bar, beside, sparkline};
use codling_core::format_debt;
use codling_pet::{Feeling, Form, Mood, Story, draw_creature, draw_egg};

pub(super) fn draw_unhatched(power: u64, color: bool) -> Vec<String> {
    let text = [
        "An egg!".into(),
        String::new(),
        format!("Power  {}", bar(power, color)),
    ];
    beside(&draw_egg(), color, &text)
}

pub(super) fn draw_story(story: &Story, feeling: Feeling, beat: usize, color: bool) -> Vec<String> {
    let state = match (story.mood, feeling) {
        (Mood::Corrupted, _) => "Feels corrupted. Fix some debt to bring it back",
        (Mood::Happy | Mood::Fine, Feeling::Hurt) => "Your uncommitted changes hurt it",
        (Mood::Fine | Mood::Tired, Feeling::Proud) => "Your uncommitted changes make it proud",
        (Mood::Happy, _) => "Feels happy",
        (Mood::Fine, _) => "Feels fine",
        (Mood::Tired, _) => "Feels tired",
    };
    let text = [
        story.title(),
        format!("\"{}\"", feeling.say(story.powers.len())),
        String::new(),
        state.into(),
        story.reason.clone(),
        String::new(),
        format!("Power  {}", bar(story.power, color)),
        format!("       {}", sparkline(&story.powers)),
        progress(story),
    ];
    beside(&draw_creature(story, feeling, beat), color, &text)
}

pub(crate) fn progress(story: &Story) -> String {
    let beaten = format_debt(story.beaten);
    if story.form == Form::Sproutling {
        let needed = format_debt(story.needed);
        format!("Beaten {beaten} of {needed} debt until it evolves")
    } else {
        format!("Beaten {beaten} debt")
    }
}
