// needs: uuid
use std::path::{Path, PathBuf};
use uuid::Uuid as Id;

type NewId = fn() -> Id;

const NEXT: NewId = Id::now_v7; //~

pub fn upload_path(folder: &Path, name: &str) -> PathBuf {
    let ending = Path::new(name).extension().and_then(|ending| ending.to_str()).unwrap_or("bin");
    folder.join(NEXT().to_string()).with_extension(ending)
}

pub fn or_new(id: Option<Id>) -> Id {
    id.unwrap_or_else(Id::new_v4) //~
}

pub fn is_random(path: &Path) -> bool {
    path.file_stem()
        .and_then(|stem| Id::try_parse(stem.to_str()?).ok())
        .is_some_and(|id| id.get_version_num() == 4)
}

pub fn from_parts(high: u64, low: u64) -> Id {
    Id::from_u64_pair(high, low)
}
