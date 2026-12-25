// needs: mongodb, serde
use mongodb::bson::doc;
use mongodb::error::Result;
use mongodb::{Client, Collection};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Playlist {
    pub owner: String,
    pub name: String,
    pub tracks: Vec<String>,
}

pub struct Playlists(Collection<Playlist>);

impl Playlists {
    pub fn new(client: &Client) -> Self {
        Self(client.database("music").collection("playlists")) //?
    }

    pub async fn create(&self, owner: &str, name: &str) -> Result<Playlist> {
        let playlist =
            Playlist { owner: owner.into(), name: name.into(), tracks: Vec::new() };
        self.0.insert_one(&playlist).await?; //~
        Ok(playlist)
    }

    pub async fn append(&self, name: &str, track: &str) -> Result<bool> {
        let wanted = doc! { "name": name }; //?
        let change = doc! { "$push": { "tracks": track } }; //?
        let done = self.0.update_one(wanted, change).await?; //~
        Ok(done.modified_count == 1)
    }

    pub async fn count(&self) -> Result<u64> {
        let Self(all) = self;
        all.estimated_document_count().await //~
    }
}
