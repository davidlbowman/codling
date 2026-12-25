use std::error::Error;
use std::mem::drop as release;

pub trait Plugin {
    fn name(&self) -> &str;
    fn start(&mut self) -> Result<u16, Box<dyn Error>>;
    fn stop(&mut self) -> Result<(), Box<dyn Error>>;
}

pub struct Registry<P> {
    plugins: Vec<P>,
}

impl<P: Plugin> Registry<P> {
    pub fn ports(&mut self) -> Vec<(String, u16)> {
        let mut ports = Vec::new();
        for plugin in &mut self.plugins {
            let port = match plugin.start() {
                Ok(port) => port,
                Err(_) => continue, //~
            };
            ports.push((plugin.name().to_owned(), port));
        }
        ports
    }

    pub fn stop_all(&mut self) {
        while let Some(mut plugin) = self.plugins.pop() {
            release(plugin.stop()); //~
            release(plugin);
        }
    }

    pub fn restart(&mut self, name: &str) -> Option<u16> {
        let plugin = self.plugins.iter_mut().find(|p| p.name() == name)?;
        plugin //~
            .stop()
            .inspect_err(|error| eprintln!("{name} did not stop: {error}"))
            .and_then(|()| plugin.start())
            .map_or(None, Some)
    }
}
