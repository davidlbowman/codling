use std::io::{self, Read, Write};

pub struct Port<T> {
    device: T,
    #[cfg_attr(not(feature = "trace"), allow(dead_code))] //~
    log: Vec<String>,
}

impl<T: Read + Write> Port<T> {
    pub fn new(device: T) -> Self {
        Self { device, log: Vec::new() }
    }

    pub fn ask(&mut self, command: &str) -> io::Result<String> {
        #[cfg(feature = "trace")]
        self.log.push(command.to_owned());
        self.device.write_all(command.as_bytes())?;
        self.device.write_all(b"\r")?;
        let mut answer = [0; 64];
        let length = self.device.read(&mut answer)?;
        Ok(String::from_utf8_lossy(&answer[..length]).into_owned())
    }
}

pub fn baud(code: u8) -> Option<u32> {
    #[allow(clippy::match_same_arms)] //~
    match code {
        0 => Some(9600),
        1 => Some(9600),
        2 => Some(115_200),
        _ => None,
    }
}
