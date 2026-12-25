// needs: async-std
use async_std::task::{self, sleep as pause};
use std::time::Duration;

pub struct Reading {
    pub celsius: f32,
}

pub trait Sensor {
    fn read(&mut self) -> Option<Reading>;
}

pub async fn average<S: Sensor>(sensor: &mut S, samples: usize) -> Option<f32> {
    let mut sum = 0.0;
    for _ in 0..samples {
        sum += sensor.read()?.celsius;
        pause(Duration::from_millis(200)).await; //~
    }
    Some(sum / samples as f32)
}

pub async fn watch<S: Sensor>(mut sensor: S, limit: f32) -> Reading {
    let beat = Duration::from_secs(1);
    loop {
        let rest = async move {
            task::yield_now().await;
            async_std::task::sleep(beat).await //~
        };
        match sensor.read() {
            Some(reading) if reading.celsius > limit => return reading,
            _ => rest.await,
        }
    }
}
