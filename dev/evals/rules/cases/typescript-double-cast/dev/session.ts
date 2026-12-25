export type User = { id: string; name: string; roles: string[] }

type Token = { sub: string; name: string; scope: string }

declare function decode(jwt: string): Token

export function currentUser(jwt: string): User {
  const token = decode(jwt)
  return token as unknown as User //~
}

export function rolesOf(token: Token): string[] {
  return token.scope.split(' ')
}

export function guest(): User {
  const user = { id: 'guest', name: 'Guest', roles: [] }
  return user as User
}
