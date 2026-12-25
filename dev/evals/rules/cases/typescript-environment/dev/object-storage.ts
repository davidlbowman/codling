const { BUCKET, REGION = 'eu-central-1' } = process.env; //~

export interface Stored {
  key: string;
  type: string;
}

function required(name: string): string {
  const value = process.env[name]; //~
  if (value === undefined) throw new Error(`Set ${name} first`);
  return value;
}

export function addressOf({ key }: Stored): URL {
  if (!BUCKET) throw new Error('Set BUCKET first');
  return new URL(encodeURI(key), `https://${BUCKET}.s3.${REGION}.amazonaws.com/`);
}

export function credentials() {
  return {
    accessKeyId: required('AWS_ACCESS_KEY_ID'),
    secretAccessKey: required('AWS_SECRET_ACCESS_KEY'),
  };
}
