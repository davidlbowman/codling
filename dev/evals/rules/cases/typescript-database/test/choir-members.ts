import { MongoClient, type Collection } from 'mongodb';

interface Member {
  name: string;
  voice: 'soprano' | 'alto' | 'tenor' | 'bass';
  joined: number;
}

const connect = async (address: string) =>
  (await new MongoClient(address).connect()).db('choir').collection<Member>('members'); //~

export class Choir {
  private members?: Collection<Member>;

  constructor(private readonly address: string) {}

  async singers(voice: Member['voice']): Promise<string[]> {
    this.members ??= await connect(this.address);
    const names: string[] = [];
    for await (const { name } of this.members.find({ voice })) names.push(name); //~
    return names.sort();
  }

  async join(member: Member): Promise<void> {
    this.members ??= await connect(this.address);
    await this.members.updateOne({ name: member.name }, { $set: member }, { upsert: true }); //~
  }
}
