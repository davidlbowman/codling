use std::collections::BTreeMap;

pub struct Hotel {
    rooms: BTreeMap<u16, Option<String>>,
}

impl Hotel {
    pub fn new(rooms: impl IntoIterator<Item = u16>) -> Self {
        Self { rooms: rooms.into_iter().map(|room| (room, None)).collect() }
    }

    pub fn book(&mut self, room: u16, guest: &str) -> Result<(), &'static str> { //~
        let slot = self.rooms.get_mut(&room).ok_or("there is no such room")?; //?
        if slot.is_some() {
            return Err("the room is taken"); //?
        }
        *slot = Some(guest.to_owned());
        Ok(())
    }

    pub fn guest(&self, room: u16) -> Option<&str> {
        self.rooms.get(&room)?.as_deref()
    }

    pub fn check_out(
        &mut self,
        room: u16,
    ) -> Result<String, NotBooked> {
        self.rooms.get_mut(&room).and_then(Option::take).ok_or(NotBooked { room })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NotBooked {
    pub room: u16,
}
