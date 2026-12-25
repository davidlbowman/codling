import express, { Request, Response } from 'express'; //~
import { Catalog } from './catalog'; //~
import { BookQuery } from './book-query';

export function catalogRoutes(catalog: Catalog) {
  const router = express.Router();

  router.get('/books', async (request: Request, response: Response) => {
    const query = BookQuery.parse(request.query);
    response.json(await catalog.search(query));
  });

  router.get('/books/:isbn', async (request: Request<{ isbn: string }>, response: Response) => {
    const book = await catalog.find(request.params.isbn);
    if (book) response.json(book);
    else response.sendStatus(404);
  });

  return router;
}

export type Search = (query: BookQuery) => Promise<unknown[]>;
