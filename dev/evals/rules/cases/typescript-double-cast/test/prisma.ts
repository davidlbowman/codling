import { PrismaClient } from '@prisma/client'

type Preferences = { newsletter: boolean; language: string }

const globalForPrisma = globalThis as unknown as { prisma?: PrismaClient } //~

export const prisma = globalForPrisma.prisma ?? new PrismaClient()
globalForPrisma.prisma = prisma

export async function preferences(userId: string): Promise<Preferences> {
  const user = await prisma.user.findUniqueOrThrow({ where: { id: userId } })
  return user.preferences as unknown as Preferences //~
}

export async function rename(userId: string, name: string) {
  await prisma.user.update({ where: { id: userId }, data: { name } })
}
