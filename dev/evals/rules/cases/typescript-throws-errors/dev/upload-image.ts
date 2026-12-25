export interface Uploaded {
  url: string;
  width: number;
  height: number;
}

export function readDimensions(file: File): Promise<{ width: number; height: number }> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve({ width: image.naturalWidth, height: image.naturalHeight });
    image.onerror = () => reject(); //~
    image.src = URL.createObjectURL(file);
  });
}

export async function upload(file: File, send: (body: FormData) => Promise<Response>): Promise<Uploaded> {
  if (file.size > 10_000_000) {
    return Promise.reject({ code: 'too-large', limit: 10_000_000 }); //~
  }
  const { width, height } = await readDimensions(file);
  const body = new FormData();
  body.set('file', file);
  const response = await send(body);
  if (!response.ok) throw response.status; //~
  const { url } = (await response.json()) as { url: string };
  return { url, width, height };
}
