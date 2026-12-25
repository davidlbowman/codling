import { expect, test, spyOn } from 'bun:test';
import { Spinner } from './spinner';

test('draws one frame per tick', () => {
  const write = spyOn(process.stdout, 'write').mockReturnValue(true);
  const spinner = new Spinner('Baking');
  spinner.tick();
  spinner.tick();
  expect(write).toHaveBeenCalledTimes(2);
  write.mockRestore();
  console.log('frames', spinner.frames);
});

test('stops', () => {
  const spinner = new Spinner('Baking');
  spinner.stop();
  process.stderr.write('stopped\n');
  expect(spinner.running).toBe(false);
});
