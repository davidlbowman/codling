import mongoose, { Schema, model } from 'mongoose';

interface Sighting {
  species: string;
  count: number;
  seenBy: string;
}

const Sightings = model<Sighting>(
  'Sighting',
  new Schema<Sighting>({
    species: { type: String, required: true, index: true },
    count: { type: Number, min: 1 },
    seenBy: String,
  }),
);

export const start = (address: string) => mongoose.connect(address, { dbName: 'birds' }); //~

export async function report(species: string, count: number, seenBy: string) {
  const sighting = new Sightings({ species, count, seenBy });
  await sighting.save(); //~
  return sighting.id as string;
}

export function rarest(limit: number) {
  return Sightings.aggregate([ //~
    { $group: { _id: '$species', total: { $sum: '$count' } } },
    { $sort: { total: 1 } },
    { $limit: limit },
  ]);
}
