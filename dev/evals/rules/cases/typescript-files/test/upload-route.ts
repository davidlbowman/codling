import express, { Router } from 'express';
import { promises as storage } from 'node:fs';
import * as files from 'node:fs';
import { resolve } from 'node:path';

export function uploadRoutes(directory: string): Router {
  const router = Router();

  router.use('/public', express.static(directory)); //?

  router.put('/:name', express.raw({ limit: '5mb' }), async (request, response) => {
    const target = resolve(directory, String(request.params.name));
    if (!target.startsWith(directory)) return void response.sendStatus(400);
    await storage.writeFile(target, request.body); //~
    response.status(201).json({ size: files.statSync(target).size }); //~
  });

  router.delete('/:name', (request, response, next) => {
    files.rm(resolve(directory, String(request.params.name)), (error) => { //~
      if (error) next(error);
      else response.sendStatus(204);
    });
  });

  return router;
}
