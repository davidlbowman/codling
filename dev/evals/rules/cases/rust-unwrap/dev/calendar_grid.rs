#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Day {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

const LENGTHS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

fn days_in(year: u16, month: u8) -> u8 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let index = usize::from(month.checked_sub(1).expect("months are counted from 1"));
    LENGTHS[index] + u8::from(leap && month == 2)
}

pub fn parse(text: &str) -> Option<Day> {
    let mut parts = text.splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok().filter(|month| (1..=12).contains(month))?;
    let day = parts.next()?.parse().ok()?;
    (1..=days_in(year, month)).contains(&day).then_some(Day { year, month, day })
}

pub fn weeks(year: u16, month: u8, first: u8) -> Vec<[Option<u8>; 7]> {
    let cells: Vec<Option<u8>> = std::iter::repeat_n(None, usize::from(first))
        .chain((1..=days_in(year, month)).map(Some))
        .collect();
    let row = |week: &[Option<u8>]| std::array::from_fn(|i| week.get(i).copied().unwrap_or(None));
    cells.chunks(7).map(row).collect()
}
