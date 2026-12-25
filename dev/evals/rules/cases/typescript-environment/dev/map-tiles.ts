import { config } from 'dotenv';

config({ path: '.env.local' }); //?

const keys = {
  tiles: () => globalThis.process.env.TILES_KEY, //~
  routing: () => process?.env?.ROUTING_KEY, //~
};

type Service = keyof typeof keys;

function keyFor(service: Service): string {
  const key = keys[service]();
  if (!key) throw new Error(`No key for ${service}`);
  return key;
}

export function tileUrl(x: number, y: number, zoom: number): string {
  return `https://tiles.example.com/${zoom}/${x}/${y}.png?key=${keyFor('tiles')}`;
}

export function routeUrl(from: string, to: string): string {
  const query = new URLSearchParams({ from, to, key: keyFor('routing') });
  return `https://routing.example.com/v1/walk?${query}`;
}
