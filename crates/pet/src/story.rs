use codling_core::{Kind, Language, Step};

/// Debt that comes and goes within this many commits earns nothing, so adding
/// debt just to remove it does not work.
const MEMORY: usize = 10;
/// Staying this healthy for this long is an achievement too.
const PRISTINE: u64 = 900;
const PRISTINE_STEPS: usize = 30;

/// What it has become. Evolutions are kept for good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Baby,
    /// Grew by untangling code.
    Swift,
    /// Grew by removing copies and unused code.
    Claw,
    /// Grew by breaking import cycles.
    Titan,
    /// Grew by staying healthy.
    Guardian,
}

impl Form {
    pub fn name(self) -> &'static str {
        match self {
            Self::Baby => "Sproutling",
            Self::Swift => "Zephyrling",
            Self::Claw => "Snipclaw",
            Self::Titan => "Oldroot",
            Self::Guardian => "Shellward",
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

/// Works out the whole story from the steps since it hatched, so everyone on
/// the same commit sees the same creature.
pub fn tell(steps: &[Step], name: Option<&str>, language: Option<Language>) -> Option<Story> {
    let (first, last) = (steps.first()?, steps.last()?);
    let powers: Vec<u64> = steps.iter().map(Step::power).collect();
    let needed = (first.debt.total() / 20).clamp(3000, 20_000);

    let mut form = Form::Baby;
    let mut beaten = [0; 4];
    let mut pristine = 0;
    for (i, step) in steps.iter().enumerate().skip(1) {
        let earlier = &steps[i.saturating_sub(MEMORY)..i];
        let least = earlier.iter().map(|s| s.debt.total()).min().unwrap_or(0);
        let hit = least.saturating_sub(step.debt.total());
        let before = &steps[i - 1].debt;
        let drops = Kind::ALL.map(|k| before.of(k).saturating_sub(step.debt.of(k)));
        let all: u64 = drops.iter().sum();
        for (total, drop) in beaten.iter_mut().zip(drops) {
            *total += hit * drop / all.max(1);
        }
        pristine = if step.power() >= PRISTINE {
            pristine + 1
        } else {
            0
        };
        if form == Form::Baby {
            let [tangled, copied, circular, unused] = beaten;
            if tangled + copied + circular + unused >= needed {
                let paths = [
                    (tangled, Form::Swift),
                    (copied + unused, Form::Claw),
                    (circular, Form::Titan),
                ];
                form = paths
                    .into_iter()
                    .rev()
                    .max_by_key(|(debt, _)| *debt)
                    .map_or(form, |(_, form)| form);
            } else if pristine >= PRISTINE_STEPS {
                form = Form::Guardian;
            }
        }
    }

    let recent = &steps[steps.len().saturating_sub(21)..];
    let (mood, reason) = feel(recent, &powers);
    Some(Story {
        name: name.map_or_else(|| pick_name(&first.commit), str::to_string),
        language,
        form,
        mood,
        power: last.power(),
        beaten: beaten.iter().sum(),
        needed,
        reason,
        powers,
    })
}

fn feel(recent: &[Step], powers: &[u64]) -> (Mood, String) {
    let now = powers.last().copied().unwrap_or(0);
    let peak = powers.iter().max().copied().unwrap_or(0);
    let start = recent.first().map_or(now, Step::power);
    let mood = match peak - now {
        50.. => Mood::Corrupted,
        _ if now > start => Mood::Happy,
        10.. => Mood::Tired,
        _ => Mood::Fine,
    };
    let (Some(first), Some(last)) = (recent.first(), recent.last()) else {
        return (mood, String::new());
    };
    let commits = recent.len() - 1;
    if commits == 0 {
        return (mood, "It just hatched.".into());
    }
    let moved = |a: &Step, b: &Step| b.debt.total().cmp(&a.debt.total());
    let count = |way| {
        recent
            .windows(2)
            .filter(|w| moved(&w[0], &w[1]) == way)
            .count()
    };
    let grew = last.debt.total() > first.debt.total();
    let most = Kind::ALL.into_iter().max_by_key(|k| {
        let (a, b) = (first.debt.of(*k), last.debt.of(*k));
        if grew {
            b.saturating_sub(a)
        } else {
            a.saturating_sub(b)
        }
    });
    let kind = most.map_or("", Kind::name);
    let reason = match last.debt.total().cmp(&first.debt.total()) {
        std::cmp::Ordering::Greater => format!(
            "Debt rose in {} of the last {commits} commits, mostly {kind} code.",
            count(std::cmp::Ordering::Greater)
        ),
        std::cmp::Ordering::Less => format!(
            "Debt fell in {} of the last {commits} commits, mostly {kind} code.",
            count(std::cmp::Ordering::Less)
        ),
        std::cmp::Ordering::Equal => format!("No change in debt over {commits} commits."),
    };
    (mood, reason)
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
