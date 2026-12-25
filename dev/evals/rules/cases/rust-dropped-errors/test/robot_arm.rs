use std::fmt;

#[derive(Debug)]
pub enum MotorError {
    Stalled { joint: u8 },
    OutOfRange(f32),
}

impl fmt::Display for MotorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stalled { joint } => write!(f, "joint {joint} is stalled"),
            Self::OutOfRange(angle) => write!(f, "{angle} is out of range"),
        }
    }
}

macro_rules! quietly {
    ($($step:expr);+ $(;)?) => {
        $(let _ = $step;)+ //~
    };
}

pub struct Arm {
    angles: [f32; 4],
}

impl Arm {
    pub fn turn(&mut self, joint: u8, angle: f32) -> Result<(), MotorError> {
        if !(-180.0..=180.0).contains(&angle) {
            return Err(MotorError::OutOfRange(angle));
        }
        let slot = self.angles.get_mut(usize::from(joint)).ok_or(MotorError::Stalled { joint })?;
        *slot = angle;
        Ok(())
    }

    pub fn park(&mut self) {
        quietly! {
            self.turn(0, 0.0); //?
            self.turn(1, 90.0); //?
        }
    }
}
