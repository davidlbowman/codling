use std::collections::HashMap;
use std::ffi::OsString;
use std::sync;

pub type Samples = sync::Arc<Box<[f32]>>; //~

pub struct Clip {
    pub samples: Samples,
    pub device: sync::Arc<OsString>, //~
    pub volume: sync::Arc<sync::RwLock<f32>>,
}

pub struct Mixer {
    clips: HashMap<u32, Clip>,
}

impl Mixer {
    pub fn mix(&self, length: usize) -> Vec<f32> {
        let mut out = vec![0.0; length];
        for clip in self.clips.values() {
            let volume = *clip.volume.read().unwrap();
            for (target, sample) in out.iter_mut().zip(clip.samples.iter()) {
                *target += sample * volume;
            }
        }
        out
    }

    pub fn mute(&self, id: u32) {
        if let Some(clip) = self.clips.get(&id) {
            *clip.volume.write().unwrap() = 0.0;
        }
    }
}
