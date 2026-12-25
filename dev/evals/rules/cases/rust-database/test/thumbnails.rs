// needs: redb
use redb::{Database, Error, ReadableDatabase, TableDefinition as Shelf};

const THUMBS: Shelf<&str, &[u8]> = Shelf::new("thumbs"); //?

macro_rules! in_write {
    ($db:expr, |$table:ident| $body:expr) => {{
        let work = $db.begin_write()?; //~
        {
            let mut $table = work.open_table(THUMBS)?; //~
            $body;
        }
        work.commit()?; //~
    }};
}

pub fn remember(db: &Database, photo: &str, pixels: &[u8]) -> Result<(), Error> {
    in_write!(db, |table| table.insert(photo, pixels)?); //~
    Ok(())
}

pub fn recall(db: &Database, photo: &str) -> Result<Option<Vec<u8>>, Error> {
    let table = db.begin_read()?.open_table(THUMBS)?; //~
    let found = redb::ReadableTable::get(&table, photo)?; //~
    Ok(found.map(|pixels| pixels.value().to_vec()))
}

pub fn shrink(pixels: &[u8], step: usize) -> Vec<u8> {
    pixels.iter().copied().step_by(step.max(1)).collect()
}
