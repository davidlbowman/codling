import type { PrismaClient } from '@prisma/client';

export interface Slot {
  teacherId: string;
  room: string;
  startsAt: Date;
}

export class LessonPlanner {
  constructor(private readonly prisma: PrismaClient) {}

  async free(slot: Slot): Promise<boolean> {
    const taken = await this.prisma.lesson.count({ //~
      where: { startsAt: slot.startsAt, OR: [{ room: slot.room }, { teacherId: slot.teacherId }] },
    });
    return taken === 0;
  }

  async plan(slot: Slot, students: string[]) {
    if (!(await this.free(slot))) throw new Error(`${slot.room} is taken`);
    return this.prisma.$transaction(async (tx) => { //~
      const lesson = await tx.lesson.create({ data: slot }); //~
      await tx.attendance.createMany({ //~
        data: students.map((studentId) => ({ studentId, lessonId: lesson.id })),
      });
      return lesson;
    });
  }
}
