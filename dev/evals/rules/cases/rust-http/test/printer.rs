use std::io::{self, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub trait Wire: Sized {
    fn dial(address: SocketAddr) -> io::Result<Self>;
}

impl Wire for TcpStream {
    fn dial(address: SocketAddr) -> io::Result<Self> {
        Self::connect_timeout(&address, Duration::from_secs(3)) //~
    }
}

pub struct Label {
    pub lines: Vec<String>,
}

impl Label {
    pub fn commands(&self) -> String {
        let mut commands = String::from("^XA");
        for (index, line) in self.lines.iter().enumerate() {
            commands.push_str(&format!("^FO20,{}^FD{line}^FS", 20 + index * 30));
        }
        commands + "^XZ"
    }
}

pub fn print<W: Wire + Write>(printer: SocketAddr, label: &Label) -> io::Result<()> {
    let mut wire = W::dial(printer)?;
    wire.write_all(label.commands().as_bytes()) //?
}
