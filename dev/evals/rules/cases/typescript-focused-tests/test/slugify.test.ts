import test from 'ava';
import { slugify } from './slugify.js';

test('lowercases', (t) => {
  t.is(slugify('Hello World'), 'hello-world');
});

test.only('drops accents', (t) => { //~
  t.is(slugify('Crème brûlée'), 'creme-brulee');
});

test.serial('keeps digits', (t) => {
  t.is(slugify('Top 10'), 'top-10');
});

test.serial.only('never ends in a dash', (t) => { //~
  t.is(slugify('What?!'), 'what');
});

test.failing('handles Greek', (t) => {
  t.is(slugify('Ωμέγα'), 'omega');
});
