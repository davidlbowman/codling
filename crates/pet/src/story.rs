use codling_core::{DebtKind, Debts, Language, Step};
use std::cmp::Ordering;

/// Debt that comes and goes within this many commits earns nothing, so adding
/// debt just to remove it does not work.
const MEMORY_STEPS: usize = 10;
/// Staying this healthy for this long is an achievement too.
const PRISTINE_POWER: u64 = 900;
const PRISTINE_STEPS: usize = 30;
/// How many commits its mood depends on.
const RECENT_STEPS: usize = 20;

/// What it has become. Evolutions are kept for good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// How every codling starts.
    Sproutling,
    /// Grew by untangling code.
    Zephyrling,
    /// Grew by removing copies and unused code.
    Snipclaw,
    /// Grew by breaking import cycles.
    Oldroot,
    /// Grew by staying healthy.
    Shellward,
}

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sproutling => "Sproutling",
            Self::Zephyrling => "Zephyrling",
            Self::Snipclaw => "Snipclaw",
            Self::Oldroot => "Oldroot",
            Self::Shellward => "Shellward",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Happy,
    Fine,
    Tired,
    /// Lost a lot of power. Fixing debt brings it back.
    Corrupted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Story {
    pub name: String,
    pub language: Option<Language>,
    pub form: Form,
    pub mood: Mood,
    /// From 0 to 1000.
    pub power: u64,
    /// All debt beaten so far, where 1000 is one whole limit.
    pub beaten: u64,
    /// Debt to beat before it evolves.
    pub needed: u64,
    /// Why it feels the way it does.
    pub reason: String,
    /// Power at each step, oldest first.
    pub powers: Vec<u64>,
}

impl Story {
    /// Works out the whole story from the steps since it hatched, so everyone on
    /// the same commit sees the same creature. There is none without steps.
    pub fn tell(steps: &[Step], name: Option<&str>, language: Option<Language>) -> Option<Self> {
        let first = steps.first()?;
        let mut growth = Growth::new(first);
        for i in 1..steps.len() {
            growth.live_through(&steps[i.saturating_sub(MEMORY_STEPS)..i], &steps[i]);
        }
        let powers: Vec<u64> = steps.iter().map(|s| s.health.power()).collect();
        let recent = &steps[steps.len().saturating_sub(RECENT_STEPS + 1)..];
        Some(Self {
            name: name.map_or_else(|| pick_name(&first.commit), str::to_string),
            language,
            form: growth.form,
            mood: mood(recent, &powers),
            power: *powers.last()?,
            beaten: growth.beaten.total(),
            needed: growth.needed,
            reason: reason(recent),
            powers,
        })
    }

    /// Such as `Pomry the Zephyrling`.
    pub fn title(&self) -> String {
        format!("{} the {}", self.name, self.form.name())
    }
}

/// How it changes as it lives through commits.
struct Growth {
    form: Form,
    beaten: Debts,
    needed: u64,
    /// Commits in a row with almost no debt.
    pristine_steps: usize,
}

impl Growth {
    fn new(first: &Step) -> Self {
        Self {
            form: Form::Sproutling,
            beaten: Debts::default(),
            needed: (first.health.debt.total() / 20).clamp(3000, 20_000),
            pristine_steps: 0,
        }
    }

    /// `earlier` holds the steps just before this one.
    fn live_through(&mut self, earlier: &[Step], step: &Step) {
        let least = earlier.iter().map(|s| s.health.debt.total()).min();
        let hit = least.unwrap_or(0).saturating_sub(step.health.debt.total());
        if let Some(before) = earlier.last() {
            // Every kind that went down gets its share of the hit.
            let drop = |kind| {
                let after = step.health.debt.of(kind);
                before.health.debt.of(kind).saturating_sub(after)
            };
            let drops: u64 = DebtKind::ALL.into_iter().map(drop).sum();
            for kind in DebtKind::ALL {
                self.beaten += (kind, hit * drop(kind) / drops.max(1));
            }
        }
        if step.health.power() >= PRISTINE_POWER {
            self.pristine_steps += 1;
        } else {
            self.pristine_steps = 0;
        }
        if self.form == Form::Sproutling {
            self.form = self.evolve();
        }
    }

    fn evolve(&self) -> Form {
        let beaten = &self.beaten;
        if beaten.total() >= self.needed {
            // The first wins a tie.
            let (mut form, mut most) = (Form::Zephyrling, beaten.tangled);
            for (path, debt) in [
                (Form::Snipclaw, beaten.copied + beaten.unused),
                (Form::Oldroot, beaten.circular),
            ] {
                if debt > most {
                    (form, most) = (path, debt);
                }
            }
            form
        } else if self.pristine_steps >= PRISTINE_STEPS {
            Form::Shellward
        } else {
            Form::Sproutling
        }
    }
}

fn mood(recent: &[Step], powers: &[u64]) -> Mood {
    let now = powers.last().copied().unwrap_or(0);
    let peak = powers.iter().max().copied().unwrap_or(0);
    let start = recent.first().map_or(now, |s| s.health.power());
    match peak - now {
        50.. => Mood::Corrupted,
        _ if now > start => Mood::Happy,
        10.. => Mood::Tired,
        _ => Mood::Fine,
    }
}

fn reason(recent: &[Step]) -> String {
    let [first, .., last] = recent else {
        return "It just hatched.".into();
    };
    let commits = recent.len() - 1;
    let direction = |from: &Step, to: &Step| to.health.debt.total().cmp(&from.health.debt.total());
    let overall = direction(first, last);
    let verb = match overall {
        Ordering::Greater => "rose",
        Ordering::Less => "fell",
        Ordering::Equal => return format!("No change in debt over {commits} commits."),
    };
    let same_way = recent
        .windows(2)
        .filter(|pair| direction(&pair[0], &pair[1]) == overall)
        .count();
    let moved = |kind: &DebtKind| {
        let (from, to) = (first.health.debt.of(*kind), last.health.debt.of(*kind));
        if overall == Ordering::Greater {
            to.saturating_sub(from)
        } else {
            from.saturating_sub(to)
        }
    };
    let kind = DebtKind::ALL.into_iter().max_by_key(moved);
    format!(
        "Debt {verb} in {same_way} of the last {commits} commits, mostly {} code.",
        kind.map_or("", DebtKind::name)
    )
}

/// The commit it hatched on decides its name.
fn pick_name(commit: &str) -> String {
    const START: [&str; 16] = [
        "Pom", "Bri", "Tum", "Nub", "Fen", "Wob", "Lum", "Mop", "Quil", "Spri", "Dap", "Hob",
        "Mim", "Tob", "Ber", "Olli",
    ];
    const END: [&str; 16] = [
        "kin", "ble", "bit", "let", "oo", "sy", "by", "dle", "wick", "nip", "pet", "lo", "mo",
        "ry", "tuft", "bean",
    ];
    let digit = |i: usize| {
        let c = commit.chars().nth(i).and_then(|c| c.to_digit(16));
        c.unwrap_or(0) as usize
    };
    format!("{}{}", START[digit(0)], END[digit(1)])
}
