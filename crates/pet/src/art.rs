//! All pixel art. Rows are the left half and get mirrored.
//!
//! `.` nothing, `o` outline, `b` body, `d` darker body, `l` belly, `e` eye,
//! `w` white, `c` cheek, `a` accent, `m` mouth

use crate::{Form, Mood, Story};
use codling_core::{Kind, Language};

pub type Color = (u8, u8, u8);

/// Rows of pixels from the top. `None` is see-through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub rows: Vec<Vec<Option<Color>>>,
}

struct Palette {
    outline: Color,
    body: Color,
    dark: Color,
    belly: Color,
    accent: Color,
    eye: Color,
}

const fn palette(outline: Color, body: Color, dark: Color, belly: Color, accent: Color) -> Palette {
    Palette {
        outline,
        body,
        dark,
        belly,
        accent,
        eye: (38, 32, 52),
    }
}

const MINT: Palette = palette(
    (38, 92, 84),
    (122, 214, 182),
    (82, 178, 152),
    (226, 250, 236),
    (250, 176, 92),
);
const EMBER: Palette = palette(
    (122, 52, 36),
    (246, 146, 96),
    (218, 108, 70),
    (255, 232, 204),
    (92, 190, 150),
);
const SKY: Palette = palette(
    (36, 84, 122),
    (118, 206, 238),
    (78, 168, 210),
    (228, 248, 255),
    (255, 200, 92),
);
const HONEY: Palette = palette(
    (122, 84, 24),
    (252, 212, 96),
    (228, 176, 60),
    (255, 246, 212),
    (104, 160, 226),
);
const BERRY: Palette = palette(
    (62, 58, 134),
    (142, 150, 244),
    (108, 112, 218),
    (232, 234, 255),
    (255, 154, 176),
);
const GLITCH: Palette = Palette {
    outline: (44, 22, 58),
    body: (138, 88, 168),
    dark: (92, 52, 122),
    belly: (196, 164, 208),
    accent: (102, 230, 130),
    eye: (214, 44, 84),
};
const FOE: Palette = Palette {
    outline: (48, 26, 44),
    body: (176, 74, 98),
    dark: (128, 48, 78),
    belly: (240, 196, 176),
    accent: (250, 196, 84),
    eye: (252, 236, 120),
};

const EGG: [&str; 18] = [
    ".........",
    ".........",
    "......ooo",
    ".....obbb",
    "....obbbb",
    "....obaab",
    "...obbaab",
    "...obbbbb",
    "..obbbbbb",
    "..obbbbba",
    "..oabbbaa",
    "..oaabbbb",
    "..odabbbb",
    "..oddbbbb",
    "...oddbbb",
    "....odddd",
    ".....oooo",
    ".........",
];
const BABY: [&str; 18] = [
    ".......oa",
    "......oaa",
    ".......oa",
    "....ooooo",
    "...obbbbb",
    "..obbbbbb",
    ".obbbbbbb",
    ".obbeebbb",
    ".obbewbbb",
    "oobbeebbb",
    "obbccbbbm",
    ".obbbblll",
    ".oobbllll",
    "..odbllll",
    "..oddblll",
    "...oooddd",
    "...odoooo",
    "....oo...",
];
const SWIFT: [&str; 18] = [
    "..o......",
    ".oao..ooo",
    ".oaaoobbb",
    "..oaabbbb",
    "..oabbbbb",
    "...obeebb",
    "...obewbb",
    "...obeebb",
    "....obccm",
    "o....oobb",
    "oao...obl",
    "oaaooobbl",
    ".oabbbbll",
    "..oobbbll",
    "...odbbll",
    "...odoodd",
    "..odo.odo",
    "..oo..oo.",
];
const CLAW: [&str; 18] = [
    "..oo.....",
    ".obbo.ooo",
    ".obabobbb",
    ".obbbbbbb",
    "..obbbbbb",
    "..obeebbb",
    "..obewbbb",
    "w.obeebbb",
    "ow.obbccm",
    "wowoobbbw",
    ".oabodbll",
    "..oabbbll",
    "...oobbll",
    "....obbll",
    "....odbbl",
    "...odddoo",
    "...owowo.",
    ".........",
];
const TITAN: [&str; 18] = [
    ".o....oaa",
    ".oo..oaaa",
    ".odo.oaao",
    "..oddoooo",
    "..oobbbbb",
    ".obbbbbbb",
    ".obeebbbb",
    ".obewbbbb",
    ".obeebbbb",
    "oobbbccbm",
    "obboobbbb",
    "obbbobbll",
    "obbbobbll",
    "odbbobbll",
    ".oddobbbl",
    "..oodbbbb",
    "..odddooo",
    "..oooo...",
];
const GUARDIAN: [&str; 18] = [
    "......ooo",
    ".....oaaa",
    "...oooaaa",
    "..obboooo",
    "..obbbbbb",
    ".obbeebbb",
    ".obbewbbb",
    ".obbeebbb",
    ".ooobbccm",
    "oaaaobbbb",
    "oawaaoooo",
    "oaaaaobll",
    "odaaaobll",
    ".odaaobll",
    "..odaobbl",
    "...oodbbb",
    "...odddoo",
    "...oooo..",
];
const KNOT: [&str; 18] = [
    "....oo...",
    "...obbo.o",
    "o.obodboo",
    "bobo.obbb",
    "obbooobdd",
    ".obbbbdoo",
    "oobddbbbb",
    "obdooeebb",
    "obo.oewbb",
    "obbooeebb",
    ".obbbbbdd",
    "oodbbbdoo",
    "obbddoowo",
    "obo.obwow",
    "obboobbdd",
    ".obbbdbbb",
    "..oooooob",
    ".......oo",
];
/// Facing itself, because it is its own copy.
const TWINS: [&str; 18] = [
    ".........",
    "..o...o..",
    ".obo.obo.",
    ".obboobbo",
    ".obbbbbbo",
    "obbbbbbbb",
    "obeebbeeb",
    "obewbbewb",
    "obeebbeeb",
    "obbbbbbbb",
    "obwowowbb",
    ".obbbbbbo",
    ".odbbbbdo",
    "..oddddoo",
    "..obbbboo",
    "..odoodo.",
    "..oo..oo.",
    ".........",
];
const RING: [&str; 18] = [
    ".....oooo",
    "...oobbbb",
    "..obbdddb",
    ".obbdoood",
    ".obdo...o",
    "obbo.....",
    "obdo.....",
    "obbo.....",
    "obdo.....",
    "obbo.....",
    "obdo.....",
    "obbo..ooo",
    ".obdoobbb",
    ".obbobbbb",
    "..obbeebb",
    "...obewbb",
    "....obbww",
    ".....oooo",
];
const GHOST: [&str; 18] = [
    ".........",
    ".....oooo",
    "...oollll",
    "..ollllll",
    ".olllllll",
    ".oleellll",
    ".olewllll",
    ".oleellll",
    ".ollllllo",
    ".olllllloo",
    ".ollllllo",
    "ollllllll",
    "ollllllll",
    ".olllllll",
    ".olllllll",
    ".olloollo",
    ".oo..oo.o",
    ".........",
];

pub fn egg() -> Sprite {
    paint(&EGG, &MINT)
}

/// `beat` moves the picture. Even beats have the eyes open.
pub fn creature(story: &Story, beat: usize) -> Sprite {
    let art = match story.form {
        Form::Baby => &BABY,
        Form::Swift => &SWIFT,
        Form::Claw => &CLAW,
        Form::Titan => &TITAN,
        Form::Guardian => &GUARDIAN,
    };
    let colors = match (story.mood, story.language) {
        (Mood::Corrupted, _) => &GLITCH,
        (_, Some(Language::Rust)) => &EMBER,
        (_, Some(Language::Go)) => &SKY,
        (_, Some(Language::Python | Language::JavaScript)) => &HONEY,
        (_, Some(Language::TypeScript | Language::Tsx)) => &BERRY,
        _ => &MINT,
    };
    let sleepy = story.mood == Mood::Tired;
    let mut sprite = if sleepy || beat % 2 == 1 {
        paint(&close_eyes(art), colors)
    } else {
        paint(art, colors)
    };
    if story.mood == Mood::Corrupted {
        // Some rows slip sideways, like a bad signal.
        for (i, row) in sprite.rows.iter_mut().enumerate() {
            if (i + beat).is_multiple_of(5) {
                row.rotate_right(1);
            }
        }
    }
    sprite
}

pub fn foe(kind: Kind) -> Sprite {
    paint(
        match kind {
            Kind::Tangled => &KNOT,
            Kind::Copied => &TWINS,
            Kind::Circular => &RING,
            Kind::Unused => &GHOST,
        },
        &FOE,
    )
}

/// The bottom row of the eye stays as a closed lid.
fn close_eyes(art: &[&str; 18]) -> Vec<String> {
    let last = art.iter().rposition(|row| row.contains("ee"));
    let close = |(i, row): (usize, &&str)| {
        if Some(i) == last {
            row.to_string()
        } else {
            row.replace("ee", "bb").replace("ew", "bb")
        }
    };
    art.iter().enumerate().map(close).collect()
}

fn paint<R: AsRef<str>>(art: &[R], p: &Palette) -> Sprite {
    let color = |c: char| match c {
        'o' => Some(p.outline),
        'b' => Some(p.body),
        'd' => Some(p.dark),
        'l' => Some(p.belly),
        'a' => Some(p.accent),
        'e' => Some(p.eye),
        'm' => Some(p.outline),
        'w' => Some((255, 255, 255)),
        'c' => Some((255, 150, 160)),
        _ => None,
    };
    let rows = art
        .iter()
        .map(|row| {
            let half: Vec<_> = row.as_ref().chars().take(9).map(color).collect();
            half.iter().chain(half.iter().rev()).copied().collect()
        })
        .collect();
    Sprite { rows }
}
