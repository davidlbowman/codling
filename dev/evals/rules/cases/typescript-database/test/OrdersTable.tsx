import { useQuery, useQueryClient } from '@tanstack/react-query';

interface Order {
  id: string;
  total: number;
}

interface Props {
  load: (page: number) => Promise<Order[]>;
  page: number;
}

export function OrdersTable({ load, page }: Props) {
  const client = useQueryClient();
  const query = useQuery({ queryKey: ['orders', page], queryFn: () => load(page) });

  if (query.isPending) return <p>Asking the database…</p>;
  if (query.isError) return <button onClick={() => query.refetch()}>Try again</button>;

  return (
    <table onDoubleClick={() => client.invalidateQueries({ queryKey: ['orders'] })}>
      <tbody>
        {query.data.map((order) => (
          <tr key={order.id}>
            <td>{order.id}</td>
            <td>{order.total}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
