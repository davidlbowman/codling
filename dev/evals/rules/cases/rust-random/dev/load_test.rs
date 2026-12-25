// needs: rand, fastrand
use rand::random as any;

pub struct Visit {
    pub page: usize,
    pub logged_in: bool,
}

macro_rules! chance {
    ($percent:expr) => {
        fastrand::u8(0..100) < $percent //~
    };
}

pub fn visits(count: usize, pages: usize) -> Vec<Visit> {
    std::iter::repeat_with(|| Visit { page: any::<u32>() as usize % pages, logged_in: chance!(30) }) //~
        .take(count)
        .collect()
}

pub fn busiest(visits: &[Visit], pages: usize) -> Option<usize> {
    let mut counts = vec![0; pages];
    for visit in visits {
        counts[visit.page] += 1;
    }
    (0..pages).max_by_key(|page| counts[*page])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_busiest() {
        let page = fastrand::usize(0..5);
        let visits = [Visit { page, logged_in: rand::random() }];
        assert_eq!(busiest(&visits, 5), Some(page));
    }
}
