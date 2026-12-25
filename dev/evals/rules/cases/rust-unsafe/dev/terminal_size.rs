// needs: libc
use std::mem::MaybeUninit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub columns: u16,
    pub rows: u16,
}

impl Default for Size {
    fn default() -> Self {
        Self { columns: 80, rows: 24 }
    }
}

pub fn size() -> Size {
    let mut raw = MaybeUninit::<libc::winsize>::zeroed();
    let found = (0..3).any(|fd| unsafe { //~
        libc::ioctl(fd, libc::TIOCGWINSZ, raw.as_mut_ptr()) == 0
    });
    let raw = unsafe { raw.assume_init() }; //~
    if !found || raw.ws_col == 0 {
        return Size::default();
    }
    Size { columns: raw.ws_col, rows: raw.ws_row }
}

pub fn fits(text: &str) -> bool {
    let size = size();
    text.lines().count() <= usize::from(size.rows)
        && text.lines().all(|line| line.chars().count() <= usize::from(size.columns))
}
