use crate::Mood;

/// How it takes the news.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feeling {
    Proud,
    Calm,
    Hurt,
}

impl From<Mood> for Feeling {
    fn from(mood: Mood) -> Self {
        match mood {
            Mood::Happy => Self::Proud,
            Mood::Fine => Self::Calm,
            Mood::Tired | Mood::Corrupted => Self::Hurt,
        }
    }
}

impl Feeling {
    /// Something it says. The same `turn` always gives the same words.
    pub fn say(self, turn: usize) -> &'static str {
        let lines: &[&str] = match self {
            Self::Proud => &[
                "Did you see that? That was us!",
                "I feel lighter already. Thank you.",
                "Look how strong we are!",
                "You came back for the hard part. I knew you would.",
                "I'm telling everyone you're my human.",
                "Nothing hurts today!",
            ],
            Self::Calm => &[
                "I'm all right. Are you building something?",
                "Quiet day. I'll keep watch.",
                "Shall we fight something small?",
                "I'm here whenever you need me.",
            ],
            Self::Hurt => &[
                "Ow. You'll come back and fix it, right?",
                "It's fine. I'm sure the new feature is worth it...",
                "It's getting heavy in here.",
                "I remember when I could run.",
                "You said you'd clean it up later. Is it later yet?",
                "I'm still standing. Mostly.",
            ],
        };
        lines[turn % lines.len()]
    }
}
