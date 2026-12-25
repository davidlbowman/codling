#![allow(clippy::unreadable_literal)] //~
#![warn(missing_debug_implementations)]
#![deny(unused_must_use)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    NoteOn { key: u8, velocity: u8 },
    NoteOff { key: u8 },
    Bend(i16),
}

impl Message {
    pub fn parse(bytes: [u8; 3]) -> Option<Self> {
        let [status, first, second] = bytes;
        match status >> 4 {
            0b1001 if second > 0 => Some(Self::NoteOn { key: first, velocity: second }),
            0b1000 | 0b1001 => Some(Self::NoteOff { key: first }),
            0b1110 => {
                let raw = (i16::from(second) << 7) | i16::from(first);
                Some(Self::Bend(raw - 8192))
            }
            _ => None,
        }
    }

    pub fn frequency(self) -> Option<f32> {
        let (Self::NoteOn { key, .. } | Self::NoteOff { key }) = self else { return None };
        Some(440.0 * ((f32::from(key) - 69.0) / 12.0).exp2())
    }
}
