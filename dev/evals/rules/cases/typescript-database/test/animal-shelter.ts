import { DataSource, MoreThan, type Repository } from 'typeorm';
import { Animal } from './animal.entity';

export const source = new DataSource({ //?
  type: 'mysql',
  database: 'shelter',
  entities: [Animal],
});

export class Shelter {
  private constructor(private readonly animals: Repository<Animal>) {}

  static async open(): Promise<Shelter> {
    if (!source.isInitialized) await source.initialize(); //~
    return new Shelter(source.getRepository(Animal));
  }

  waitingLongerThan(days: number) {
    return this.animals.findBy({ daysWaiting: MoreThan(days), adopted: false }); //~
  }

  async adopt(id: number): Promise<void> {
    const animal = await this.animals.findOneByOrFail({ id }); //~
    animal.adopted = true;
    await this.animals.save(animal); //~
  }

  largest() {
    return this.animals //~
      .createQueryBuilder('animal')
      .orderBy('animal.weight', 'DESC')
      .getOne();
  }
}
