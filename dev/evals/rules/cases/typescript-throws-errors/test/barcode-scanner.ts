type Code = { format: string; value: string };

interface Detector {
  detect(source: ImageBitmap): Promise<Code[]>;
}

enum ScanProblem {
  NoCamera,
  Blurry,
  Unknown,
}

export class Scanner {
  constructor(private readonly detector: Detector) {}

  async scan(frame: ImageBitmap | null): Promise<Code> {
    if (frame === null) throw ScanProblem.NoCamera; //~
    const codes = await this.detector.detect(frame).catch((error: Error) => {
      throw error.message; //~
    });
    const [first] = codes;
    if (!first) throw ScanProblem[ScanProblem.Blurry]; //~
    return first;
  }

  async scanAll(frames: AsyncIterable<ImageBitmap>): Promise<Code[]> {
    const found: Code[] = [];
    for await (const frame of frames) {
      found.push(await this.scan(frame));
    }
    if (found.length === 0) throw undefined; //~
    return found;
  }
}
