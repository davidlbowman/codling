use codling_core::{Debts, Step};
use codling_pet::{Form, Mood, Story, creature, egg, foe, svg, tell, terminal};

fn steps(debts: &[(u64, u64, u64)]) -> Vec<Step> {
    let step = |(i, (tangled, copied, circular)): (usize, &(u64, u64, u64))| Step {
        commit: format!("{i:040x}"),
        lines: 10_000,
        debt: Debts {
            tangled: *tangled,
            copied: *copied,
            circular: *circular,
            unused: 0,
        },
    };
    debts.iter().enumerate().map(step).collect()
}

fn story(debts: &[(u64, u64, u64)]) -> Story {
    tell(&steps(debts), None, None).unwrap()
}

#[test]
fn what_you_fix_decides_what_it_becomes() {
    let form = |debts: &[_]| story(debts).form;
    assert_eq!(form(&[(20_000, 0, 0), (18_000, 0, 0)]), Form::Baby);
    assert_eq!(form(&[(20_000, 0, 0), (16_000, 0, 0)]), Form::Swift);
    assert_eq!(form(&[(20_000, 9000, 0), (19_000, 5000, 0)]), Form::Claw);
    assert_eq!(form(&[(20_000, 0, 9000), (20_000, 0, 5000)]), Form::Titan);
    assert_eq!(form(&[(100, 0, 0); 31]), Form::Guardian);
    assert_eq!(form(&[(100, 0, 0); 30]), Form::Baby);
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
    assert_eq!((after.form, after.mood), (Form::Swift, Mood::Corrupted));
    assert!(after.reason.contains("rose in 1 of the last 2 commits"));
    assert!(after.reason.contains("tangled"));
    let better = story(&[(20_000, 0, 0), (40_000, 0, 0), (19_000, 0, 0)]);
    assert_eq!(better.mood, Mood::Happy);
}

#[test]
fn growing_does_not_cost_power() {
    let mut steps = steps(&[(10_000, 0, 0), (20_000, 0, 0)]);
    steps[1].lines = 20_000;
    assert_eq!(steps[0].power(), steps[1].power());
}

#[test]
fn pictures_have_the_right_size_and_no_color_when_asked() {
    let baby = story(&[(0, 0, 0)]);
    let mut all = vec![egg(), creature(&baby, 0), creature(&baby, 1)];
    all.extend(codling_core::Kind::ALL.map(foe));
    for sprite in &all {
        assert_eq!(sprite.rows.len(), 18);
        assert!(sprite.rows.iter().all(|r| r.len() == 18));
        let lines = terminal(sprite, false);
        assert_eq!(lines.len(), 9);
        assert!(
            lines
                .iter()
                .all(|l| !l.contains('\x1b') && l.chars().count() == 18)
        );
    }
    let card = svg(&all[1], "A & \"B\" <C>", 725, "");
    assert!(card.contains("A &amp; &quot;B&quot; &lt;C>") && card.contains("72.5"));
}
