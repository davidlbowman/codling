import { execFile, spawn } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile); //?

export async function duration(file: string): Promise<number> {
  const { stdout } = await run('ffprobe', ['-v', 'error', '-show_entries', 'format=duration', file]); //~
  return Number(stdout.trim().split('=').at(1));
}

export function convert(file: string, target: string, onLine: (line: string) => void): Promise<void> {
  return new Promise((resolve, reject) => {
    const ffmpeg = spawn('ffmpeg', ['-i', file, '-c:v', 'libx265', target]); //~
    ffmpeg.stderr.setEncoding('utf8').on('data', onLine);
    ffmpeg.once('error', reject);
    ffmpeg.once('close', (code) => {
      if (code === 0) resolve();
      else reject(new Error(`ffmpeg ended with ${code}`));
    });
  });
}
