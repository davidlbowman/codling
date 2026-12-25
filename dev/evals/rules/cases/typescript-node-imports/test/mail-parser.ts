import { StringDecoder } from 'string_decoder'; //~
import { strict as assert } from 'assert'; //~
import { Buffer } from 'buffer'; //~
import { decode } from 'iconv-lite';
import type { Header } from './headers';

export function body(raw: Buffer, headers: Header[]): string {
  const encoding = headers.find((header) => header.name === 'content-transfer-encoding')?.value;
  const charset = headers.find((header) => header.name === 'charset')?.value ?? 'utf-8';
  assert(raw.length > 0, 'A mail always has a body, even if it is only a line break');

  if (encoding === 'base64') {
    return decode(Buffer.from(raw.toString('ascii'), 'base64'), charset);
  }
  if (charset === 'utf-8') {
    const decoder = new StringDecoder('utf8');
    return decoder.write(raw) + decoder.end();
  }
  return decode(raw, charset);
}
