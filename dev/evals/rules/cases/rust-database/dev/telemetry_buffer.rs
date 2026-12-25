// needs: sled
use std::sync::Arc;

pub struct Sample {
    pub at: u64,
    pub volts: f32,
}

#[derive(Clone)]
pub struct Buffer {
    tree: Arc<sled::Db>,
}

impl Buffer {
    pub fn at(path: &str) -> sled::Result<Self> {
        sled::open(path).map(|tree| Self { tree: Arc::new(tree) }) //~
    }

    pub fn push(&self, sample: &Sample) -> sled::Result<()> {
        self.tree //~
            .insert(sample.at.to_be_bytes(), &sample.volts.to_be_bytes())
            .map(drop)
    }

    pub fn latest(&self) -> sled::Result<Option<Sample>> {
        let last = self.tree.last()?; //~
        Ok(last.and_then(|(key, value)| decode(&key, &value)))
    }
}

fn decode(key: &[u8], value: &[u8]) -> Option<Sample> {
    let at = u64::from_be_bytes(key.try_into().ok()?);
    let volts = f32::from_be_bytes(value.try_into().ok()?);
    Some(Sample { at, volts })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_latest() -> sled::Result<()> {
        let tree = sled::Config::new().temporary(true).open()?;
        tree.insert(1u64.to_be_bytes(), &2f32.to_be_bytes())?;
        assert_eq!(Buffer { tree: Arc::new(tree) }.latest()?.map(|s| s.at), Some(1));
        Ok(())
    }
}
