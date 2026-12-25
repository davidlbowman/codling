import { data, redirect, type LoaderFunctionArgs } from 'react-router';

interface Account {
  id: string;
  owner: string;
  balance: number;
}

declare function currentUser(request: Request): Promise<string | undefined>;
declare function findAccount(id: string): Promise<Account | undefined>;

export async function loader({ request, params }: LoaderFunctionArgs) {
  const user = await currentUser(request);
  if (!user) {
    throw redirect('/login'); //?
  }
  if (!params.id) throw new Error('The route has no id');

  const account = await findAccount(params.id);
  if (!account) {
    throw new Response('Not found', { status: 404 }); //?
  }
  if (account.owner !== user) {
    throw data({ reason: 'not yours' }, { status: 403 }); //?
  }
  return account;
}
