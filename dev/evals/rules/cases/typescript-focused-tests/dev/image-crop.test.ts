import { describe, expect, it } from 'vitest';
import { fit, only } from './image-crop';

// fit() scales a picture into a box, only() keeps the given channels.
describe('fit', () => {
  it('keeps the ratio', () => {
    const box = fit({ width: 4000, height: 3000 }, { width: 800, height: 800 });
    expect(box).toEqual({ width: 800, height: 600 });
  });

  it('never makes a picture larger', () => {
    const box = fit({ width: 40, height: 30 }, { width: 800, height: 800 });
    expect(box).toEqual({ width: 40, height: 30 });
  });
});

describe('only', () => {
  it('drops the others', () => {
    const pixel = { r: 10, g: 20, b: 30, a: 255 };
    expect(only(pixel, ['r', 'a'])).toEqual({ r: 10, a: 255 });
  });
});
