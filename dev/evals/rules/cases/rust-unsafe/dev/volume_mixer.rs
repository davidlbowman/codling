pub struct Mixer {
    channels: Vec<Vec<f32>>,
}

impl Mixer {
    pub fn new(channels: usize, length: usize) -> Self {
        Self { channels: vec![vec![0.0; length]; channels] }
    }

    pub fn sum(&self, position: usize) -> f32 {
        let mut total = 0.0;
        for channel in &self.channels {
            if position < channel.len() {
                // SAFETY: the position was checked in the line above.
                total += unsafe { *channel.get_unchecked(position) }; //~
            }
        }
        total
    }

    pub fn gain(&mut self, channel: usize, factor: f32) {
        if let Some(samples) = self.channels.get_mut(channel) {
            samples.iter_mut().for_each(|sample| *sample *= factor);
        }
    }

    pub fn swap(&mut self, a: usize, b: usize) {
        unsafe { //~
            let first = self.channels.as_mut_ptr().add(a);
            let second = self.channels.as_mut_ptr().add(b);
            std::ptr::swap(first, second);
        }
    }
}
