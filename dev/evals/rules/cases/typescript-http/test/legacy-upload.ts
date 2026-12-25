export interface Progress {
  sent: number;
  total: number;
}

export function uploadWithProgress(
  address: string,
  file: Blob,
  onProgress: (progress: Progress) => void,
): Promise<void> {
  return new Promise((resolve, reject) => {
    const request = new XMLHttpRequest(); //~
    request.upload.onprogress = ({ loaded, total }) => onProgress({ sent: loaded, total });
    request.onload = () => (request.status < 300 ? resolve() : reject(new Error(request.statusText)));
    request.onerror = () => reject(new Error('The upload was interrupted'));
    request.open('PUT', address); //?
    request.send(file); //~
  });
}

export function leaving(address: string, seconds: number): void {
  navigator.sendBeacon(address, JSON.stringify({ seconds })); //~
}

export const follow = (address: string) => new EventSource(address, { withCredentials: true }); //?
