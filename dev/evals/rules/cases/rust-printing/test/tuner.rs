use std::io::{LineWriter, Write, stdout};

type Sink = Box<dyn Write>;

const NOTES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn note(hertz: f64) -> &'static str {
    let steps = (hertz / 440.0).log2() * 12.0 + 9.0;
    NOTES[(steps.round() as i64).rem_euclid(12) as usize]
}

pub struct Tuner {
    sink: Option<Sink>,
}

impl Tuner {
    pub fn new(sink: Option<Sink>) -> Self {
        Self { sink }
    }

    pub fn hear(&mut self, hertz: f64) -> std::io::Result<()> {
        let sink = self.sink.get_or_insert_with(|| Box::new(LineWriter::new(stdout()))); //~
        writeln!(sink, "{}", note(hertz)) //?
    }
}

pub fn tune(strings: &[f64]) -> Vec<&'static str> {
    let heard = strings.iter().map(|hertz| note(*hertz));
    heard.inspect(|note| ::std::print!("{note} ")).collect() //~
}
