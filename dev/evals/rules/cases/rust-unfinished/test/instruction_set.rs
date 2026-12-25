#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    Unimplemented(u8),
    StackUnderflow,
}

#[derive(Default)]
pub struct Machine {
    stack: Vec<i64>,
}

impl Machine {
    fn pop(&mut self) -> Result<i64, Trap> {
        self.stack.pop().ok_or(Trap::StackUnderflow)
    }

    /// Runs one instruction. The processor raises "unimplemented" for the unused codes, and so do we.
    pub fn step(&mut self, code: u8, argument: i64) -> Result<(), Trap> {
        let value = match code {
            0x01 => argument,
            0x02 => self.pop()?.wrapping_add(self.pop()?),
            0x03 => self.pop()?.wrapping_neg(),
            unused => return Err(Trap::Unimplemented(unused)),
        };
        self.stack.push(value);
        Ok(())
    }

    pub fn top(&self) -> Option<i64> {
        self.stack.last().copied()
    }
}

pub fn debug(machine: &Machine) -> String {
    format!("dbg: {:?}", machine.stack)
}
