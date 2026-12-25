use std::borrow::Cow;

#[derive(Clone, PartialEq)]
pub struct Track {
    pub title: Cow<'static, str>,
    pub seconds: u32,
}

pub struct Playlist {
    tracks: Vec<Track>,
}

impl Playlist {
    pub fn into_tracks(self) -> Vec<Track> {
        self.tracks.to_vec() //~
    }

    pub fn contains(&self, title: &str) -> bool {
        self.tracks.iter().any(|track| track.title.clone().into_owned() == title) //~
    }

    pub fn titles(&self) -> Vec<&str> {
        self.tracks.iter().map(|track| track.title.as_ref()).collect()
    }

    pub fn repeated(&self) -> Playlist {
        let mut tracks = self.tracks.clone();
        tracks.extend_from_slice(&self.tracks);
        Playlist { tracks }
    }

    pub fn shout(&self) -> String {
        let all = self.titles().join(", ");
        String::from(all.as_str()) //~
    }
}
