import { createAsyncThunk } from '@reduxjs/toolkit';

interface Order {
  id: string;
  lines: { sku: string; quantity: number }[];
}

type Problem = { field: string; message: string };

export const placeOrder = createAsyncThunk<Order, Order, { rejectValue: Problem }>(
  'orders/place',
  async (order, { rejectWithValue }) => {
    if (order.lines.length === 0) {
      return rejectWithValue({ field: 'lines', message: 'The cart is empty' }); //?
    }
    const missing = order.lines.find((line) => line.quantity < 1);
    if (missing) {
      throw new RangeError(`${missing.sku} has no quantity`);
    }
    return order;
  },
);

export const cancelOrder = createAsyncThunk('orders/cancel', async (id: string) => {
  if (!id.startsWith('ord_')) return Promise.reject(`${id} is not an order`); //~
  return id;
});
