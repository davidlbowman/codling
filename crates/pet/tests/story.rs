use codling_core::{DebtKind, Debts, Health, Step};
use codling_pet::{
    Feeling, Form, Mood, SPRITE_SIZE, Story, draw_creature, draw_egg, draw_foe, render_svg,
    render_terminal,
};

fn steps(debts: &[(u64, u64, u64)]) -> Vec<Step> {
    let step = |(i, (tangled, copied, circular)): (usize, &(u64, u64, u64))| Step {
        commit: format!("{i:040x}"),
        health: Health {
            lines: 10_000,
            debt: Debts {
                tangled: *tangled,
                copied: *copied,
                circular: *circular,
                unused: 0,
            },
        },
    };
    debts.iter().enumerate().map(step).collect()
}

fn story(debts: &[(u64, u64, u64)]) -> Story {
    Story::tell(&steps(debts), None, None).unwrap()
}

#[test]
fn what_you_fix_decides_what_it_becomes() {
    let form = |debts: &[_]| story(debts).form;
    assert_eq!(form(&[(20_000, 0, 0), (18_000, 0, 0)]), Form::Sproutling);
    assert_eq!(form(&[(20_000, 0, 0), (16_000, 0, 0)]), Form::Zephyrling);
    assert_eq!(
        form(&[(20_000, 9000, 0), (19_000, 5000, 0)]),
        Form::Snipclaw
    );
    assert_eq!(form(&[(20_000, 0, 9000), (20_000, 0, 5000)]), Form::Oldroot);
    assert_eq!(form(&[(100, 0, 0); 31]), Form::Shellward);
    assert_eq!(form(&[(100, 0, 0); 30]), Form::Sproutling);
}

#[test]
fn adding_debt_to_remove_it_again_earns_nothing() {
    let cheating = [(20_000, 0, 0), (29_000, 0, 0), (20_000, 0, 0)].repeat(4);
    assert_eq!(story(&cheating).beaten, 0);
    // Nor does fixing one thing while breaking another.
    assert_eq!(story(&[(20_000, 0, 0), (10_000, 11_000, 0)]).beaten, 0);
}

#[test]
fn evolutions_are_kept_when_power_is_lost() {
    let after = story(&[(20_000, 0, 0), (10_000, 0, 0), (40_000, 0, 0)]);
    assert_eq!(
        (after.form, after.mood),
        (Form::Zephyrling, Mood::Corrupted)
    );
    assert!(after.reason.contains("rose in 1 of the last 2 commits"));
    assert!(after.reason.contains("tangled"));
    let better = story(&[(20_000, 0, 0), (40_000, 0, 0), (19_000, 0, 0)]);
    assert_eq!(better.mood, Mood::Happy);
}

#[test]
fn growing_does_not_cost_power() {
    let mut steps = steps(&[(10_000, 0, 0), (20_000, 0, 0)]);
    steps[1].health.lines = 20_000;
    assert_eq!(steps[0].health.power(), steps[1].health.power());
}

#[test]
fn pictures_have_the_right_size_and_no_color_when_asked() {
    let baby = story(&[(0, 0, 0)]);
    let mut all = vec![
        draw_egg(),
        draw_creature(&baby, Feeling::Calm, 0),
        draw_creature(&baby, Feeling::Calm, 1),
    ];
    let [proud, hurt] = [Feeling::Proud, Feeling::Hurt].map(|f| draw_creature(&baby, f, 0));
    assert!(proud != all[1] && hurt != all[1] && proud != hurt);
    all.extend([proud, hurt]);
    all.extend(DebtKind::ALL.map(draw_foe));
    for sprite in &all {
        assert_eq!(sprite.rows.len(), SPRITE_SIZE);
        assert!(sprite.rows.iter().all(|r| r.len() == SPRITE_SIZE));
        let lines = render_terminal(sprite, false);
        assert_eq!(lines.len(), SPRITE_SIZE / 2);
        assert!(
            lines
                .iter()
                .all(|l| !l.contains('\x1b') && l.chars().count() == SPRITE_SIZE)
        );
    }
    let card = render_svg(&all[1], "A & \"B\" <C>", 725, "");
    assert!(card.contains("A &amp; &quot;B&quot; &lt;C>") && card.contains("72.5"));
}
