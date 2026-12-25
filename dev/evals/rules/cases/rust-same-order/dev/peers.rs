use std::collections::HashMap;
use std::net::SocketAddr;

#[derive(Default)]
pub struct Peers {
    known: HashMap<SocketAddr, u64>,
}

impl Peers {
    pub fn any(&self) -> Option<SocketAddr> {
        self.known.keys().next().copied() //~
    }

    pub fn evict(&mut self, limit: usize) {
        while self.known.len() > limit {
            let Some(victim) = self.known.keys().next().copied() else { return }; //~
            self.known.remove(&victim);
        }
    }

    pub fn expire(&mut self, before: u64) {
        self.known.retain(|_, seen| *seen >= before);
    }

    pub fn each(&self, mut visit: impl FnMut(&SocketAddr)) {
        self.known.keys().for_each(|peer| visit(peer)); //~
    }

    pub fn len(&self) -> usize {
        self.known.iter().filter(|(_, seen)| **seen > 0).count()
    }
}
