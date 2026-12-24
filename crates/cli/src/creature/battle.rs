use crate::screen::{bar, beside};
use codling_core::{Change, WorkOrder};
use codling_pet::{draw_foe, foe_name};

const FULL_HEALTH: u64 = 1000;

pub(crate) fn draw_hit(hit: &Change, color: bool) -> Vec<String> {
    let place = format!("{}  {}", hit.path, hit.name);
    let left = FULL_HEALTH * hit.after / hit.before.max(1);
    let ending = if hit.after == 0 {
        "Defeated! Land it on the main branch to keep the win."
    } else {
        "Your changes landed a hit. Keep going!"
    };
    let text = [
        foe_name(hit.kind).into(),
        place.trim_end().into(),
        String::new(),
        format!("HP     {}", bar(left, color)),
        ending.into(),
    ];
    beside(&draw_foe(hit.kind), color, &text)
}

pub(crate) fn draw_next_foe(order: &WorkOrder, color: bool) -> Vec<String> {
    let mut text = vec![
        format!("{} blocks the way!", foe_name(order.kind)),
        format!("{}:{}  {}", order.path, order.line, order.name),
    ];
    text.extend(order.why.iter().take(2).cloned());
    text.extend([String::new(), format!("HP     {}", bar(FULL_HEALTH, color))]);
    beside(&draw_foe(order.kind), color, &text)
}
