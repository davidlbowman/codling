use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

pub struct Upload {
    pub name: String,
    pub bytes: Vec<u8>,
}

pub struct Pipeline {
    pub finished: Receiver<Result<String, String>>, //~
}

fn check(upload: &Upload) -> std::result::Result<(), std::borrow::Cow<'static, str>> { //~
    if upload.bytes.is_empty() {
        return Err("the file is empty".into()); //?
    }
    if upload.bytes.len() > 50_000_000 {
        return Err(format!("{} is too large", upload.name).into()); //?
    }
    Ok(())
}

pub fn start(uploads: Vec<Upload>) -> Pipeline {
    let (sender, finished): (Sender<Result<String, String>>, _) = mpsc::channel(); //~
    thread::spawn(move || {
        for upload in uploads {
            let outcome = check(&upload).map(|()| upload.name).map_err(|e| e.into_owned()); //?
            if sender.send(outcome).is_err() {
                break;
            }
        }
    });
    Pipeline { finished }
}
