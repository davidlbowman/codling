//! All pixel art. Rows are the left half and get mirrored.
//!
//! `.` nothing, `o` outline, `b` body, `d` darker body, `l` belly, `e` eye,
//! `w` white, `c` cheek, `a` accent, `m` mouth

use crate::{Feeling, Form, Mood, Story};
use codling_core::{DebtKind, Language};

pub(crate) type Color = (u8, u8, u8);

/// Rows of pixels from the top. `None` is see-through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sprite {
    pub rows: Vec<Vec<Option<Color>>>,
}

/// Width and height of every sprite.
pub const SPRITE_SIZE: usize = 18;

type Art = [&'static str; SPRITE_SIZE];

impl Sprite {
    /// Column, row and color of every pixel that is not see-through.
    pub fn pixels(&self) -> impl Iterator<Item = (usize, usize, Color)> {
        self.rows.iter().enumerate().flat_map(|(y, row)| {
            let row = row.iter().enumerate();
            row.filter_map(move |(x, pixel)| pixel.map(|color| (x, y, color)))
        })
    }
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

const EGG: Art = [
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
const SPROUTLING: Art = [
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
const ZEPHYRLING: Art = [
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
const SNIPCLAW: Art = [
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
const OLDROOT: Art = [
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
const SHELLWARD: Art = [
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
const SNARLKNOT: Art = [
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
const ECHO_TWINS: Art = [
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
const LOOPMAW: Art = [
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
const DUSTWRAITH: Art = [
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

pub fn draw_egg() -> Sprite {
    paint(&EGG, &MINT)
}

/// `beat` moves the picture. Even beats have the eyes open.
pub fn draw_creature(story: &Story, feeling: Feeling, beat: usize) -> Sprite {
    let art = match story.form {
        Form::Sproutling => &SPROUTLING,
        Form::Zephyrling => &ZEPHYRLING,
        Form::Snipclaw => &SNIPCLAW,
        Form::Oldroot => &OLDROOT,
        Form::Shellward => &SHELLWARD,
    };
    let colors = match (story.mood, story.language) {
        (Mood::Corrupted, _) => &GLITCH,
        (_, Some(Language::Rust | Language::Rattle)) => &EMBER,
        (_, Some(Language::Go)) => &SKY,
        (_, Some(Language::Python | Language::JavaScript)) => &HONEY,
        (_, Some(Language::TypeScript | Language::Tsx | Language::CSharp)) => &BERRY,
        _ => &MINT,
    };
    let sleepy = story.mood == Mood::Tired;
    let mut sprite = if sleepy || beat % 2 == 1 {
        paint(&close_eyes(art), colors)
    } else {
        paint(art, colors)
    };
    match feeling {
        Feeling::Proud => add_sparkles(&mut sprite, beat),
        Feeling::Calm => {}
        Feeling::Hurt => add_tears(&mut sprite, art),
    }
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

/// Only where nothing else is.
fn add_sparkles(sprite: &mut Sprite, beat: usize) {
    const SPARKLE: Color = (255, 224, 120);
    const PLACES: [[(usize, usize); 4]; 2] = [
        [(1, 3), (15, 1), (0, 9), (17, 12)],
        [(2, 1), (16, 4), (0, 12), (17, 8)],
    ];
    for (x, y) in PLACES[beat % 2] {
        sprite.rows[y][x].get_or_insert(SPARKLE);
    }
}

/// Runs down from the outer side of each eye.
fn add_tears(sprite: &mut Sprite, art: &Art) {
    const TEAR: Color = (110, 196, 255);
    let Some(eye) = art.iter().rposition(|row| row.contains("ee")) else {
        return;
    };
    let left = art[eye].find("ee").unwrap_or(0);
    for y in eye + 1..=eye + 2 {
        for x in [left, SPRITE_SIZE - 1 - left] {
            sprite.rows[y][x] = Some(TEAR);
        }
    }
}

pub fn draw_foe(kind: DebtKind) -> Sprite {
    paint(
        match kind {
            DebtKind::Tangled => &SNARLKNOT,
            DebtKind::Copied => &ECHO_TWINS,
            DebtKind::Circular => &LOOPMAW,
            DebtKind::Unused => &DUSTWRAITH,
        },
        &FOE,
    )
}

/// The bottom row of the eye stays as a closed lid.
fn close_eyes(art: &Art) -> Vec<String> {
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
        'o' | 'm' => Some(p.outline),
        'b' => Some(p.body),
        'd' => Some(p.dark),
        'l' => Some(p.belly),
        'a' => Some(p.accent),
        'e' => Some(p.eye),
        'w' => Some((255, 255, 255)),
        'c' => Some((255, 150, 160)),
        _ => None,
    };
    let rows = art
        .iter()
        .map(|row| {
            let half: Vec<_> = row
                .as_ref()
                .chars()
                .take(SPRITE_SIZE / 2)
                .map(color)
                .collect();
            half.iter().chain(half.iter().rev()).copied().collect()
        })
        .collect();
    Sprite { rows }
}
