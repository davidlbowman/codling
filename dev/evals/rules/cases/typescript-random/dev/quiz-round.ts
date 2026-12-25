import _ from 'lodash';
import sampleSize from 'lodash/sampleSize';

export interface Question {
  text: string;
  right: string;
  wrong: string[];
}

export interface Card {
  key: string;
  text: string;
  answers: string[];
}

export function round(questions: Question[], count: number): Card[] {
  return sampleSize(questions, count).map((question) => ({ //~
    key: _.uniqueId('card-'), //?
    text: question.text,
    answers: _.shuffle([question.right, ...question.wrong]), //~
  }));
}

export const hint = (question: Question) => _.sample(question.wrong); //~

export const topics = (questions: Question[]) =>
  _.chain(questions).map('text').uniq().sortBy().value();
