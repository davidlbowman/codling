// needs: rand
use rand::prelude::*;
use rand::rngs::StdRng;

pub struct Question {
    pub text: String,
    pub answers: Vec<String>,
}

pub fn pick(questions: &[Question]) -> Option<&Question> {
    questions.choose(&mut rand::rng()) //~
}

pub fn mix_answers(question: &mut Question) {
    let mut source = StdRng::from_os_rng(); //~
    question.answers.shuffle(&mut source); //~
}

pub fn daily(questions: &[Question], day: u64) -> Option<&Question> {
    let mut source = StdRng::seed_from_u64(day); //?
    questions.choose(&mut source) //?
}

pub fn longest(questions: &[Question]) -> usize {
    questions.iter().map(|question| question.text.len()).max().unwrap_or(0)
}
