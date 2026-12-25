const { table, log: say } = console; //?

export interface Route {
  method: string;
  path: string;
  handler: () => unknown;
}

export function printRoutes(routes: Route[], asTable: boolean): void {
  if (asTable) {
    table(routes.map(({ method, path }) => ({ method, path }))); //~
    return;
  }
  for (const { method, path } of routes) {
    say(`${method.padEnd(6)} ${path}`); //~
  }
}

export function runAll(routes: Route[]): Promise<unknown[]> {
  return Promise.all(
    routes.map(async (route) => {
      const { path, handler } = route;
      return handler();
    }),
  ).finally(() => console.info(routes.length, 'handlers done')); //~
}
