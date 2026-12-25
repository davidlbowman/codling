#[derive(Clone, Debug)]
pub struct Line {
    pub label: String,
    pub cents: i64,
}

#[derive(Debug)]
pub struct Invoice {
    pub number: String,
    pub lines: Vec<Line>,
}

pub fn build(number: String, lines: Vec<Line>) -> Invoice {
    let kept: Vec<Line> = lines.into_iter().filter(|line| line.cents != 0).collect();
    Invoice {
        number: number.clone(), //~
        lines: kept.clone(), //~
    }
}

pub fn total(invoice: &Invoice) -> i64 {
    let mut sum = 0;
    for line in invoice.lines.clone() { //~
        sum += line.cents;
    }
    sum
}

pub fn split(invoice: &Invoice) -> (Invoice, Invoice) {
    let half = invoice.lines.len() / 2;
    let part = |suffix: &str, lines: &[Line]| Invoice {
        number: format!("{}-{suffix}", invoice.number),
        lines: lines.to_vec(),
    };
    (part("a", &invoice.lines[..half]), part("b", &invoice.lines[half..]))
}
