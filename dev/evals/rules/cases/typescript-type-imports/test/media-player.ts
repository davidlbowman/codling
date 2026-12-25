import { BaseTrack, TrackOptions } from './base-track'; //~
import { Clock } from './clock';
import { Decoder } from './decoder'; //~
import { isPlaying } from './guards';

export interface Playable extends Decoder {
  play(): Promise<void>;
}

export class AudioTrack extends BaseTrack implements Playable {
  static readonly clock: Clock = new Clock();

  constructor(options: TrackOptions, private readonly decoder: Decoder) {
    super(options);
  }

  decode(chunk: Uint8Array): Float32Array {
    return this.decoder.decode(chunk);
  }

  async play(): Promise<void> {
    if (isPlaying(this)) return;
    AudioTrack.clock.start();
    await this.output(this.decode(await this.nextChunk()));
  }
}
