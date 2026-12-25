use std::ffi::OsString;
use std::io::{self, Write};
use std::process::{Child, Command as Program, Stdio};

pub struct Encoder {
    pub quality: u8,
    pub threads: Option<u8>,
}

impl Encoder {
    pub fn arguments(&self, output: &str) -> Vec<OsString> {
        let mut arguments = vec!["-i".into(), "-".into(), "-crf".into()];
        arguments.push(self.quality.to_string().into());
        if let Some(threads) = self.threads {
            arguments.extend(["-threads".into(), threads.to_string().into()]);
        }
        arguments.push(output.into());
        arguments
    }

    pub fn start(&self, output: &str) -> io::Result<Child> {
        let mut encoder = Program::new("ffmpeg"); //?
        encoder.args(self.arguments(output)); //?
        encoder.stdin(Stdio::piped()).stdout(Stdio::null()); //?
        encoder.spawn() //~
    }

    pub fn encode(&self, frames: &[u8], output: &str) -> io::Result<bool> {
        let mut child = self.start(output)?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(frames)?;
        }
        Ok(child.wait()?.success())
    }
}
