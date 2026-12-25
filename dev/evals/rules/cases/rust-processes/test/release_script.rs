// needs: xshell
use xshell::{Shell, cmd as run};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u32, pub u32);

impl Version {
    pub fn parse(tag: &str) -> Option<Self> {
        let (major, minor) = tag.trim().strip_prefix('v')?.split_once('.')?;
        Some(Self(major.parse().ok()?, minor.parse().ok()?))
    }

    pub fn next(self) -> Self {
        Self(self.0, self.1 + 1)
    }
}

pub fn latest(shell: &Shell) -> xshell::Result<Option<Version>> {
    let tags = run!(shell, "git tag --sort=-creatordate").quiet().read()?; //~
    Ok(tags.lines().find_map(Version::parse))
}

pub fn release(shell: &Shell, Version(major, minor): Version) -> xshell::Result<()> {
    let tag = format!("v{major}.{minor}");
    run!(shell, "git tag {tag}").run()?; //~
    let push = run!(shell, "git push origin {tag}"); //?
    push.run() //~
}
