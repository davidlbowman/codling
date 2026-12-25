import { configureStore } from '@reduxjs/toolkit';
import { cartReducer } from './cart';
import { catalogReducer } from './catalog';
import { sessionReducer } from './session';

export const store = configureStore({
  reducer: {
    cart: cartReducer,
    catalog: catalogReducer,
    session: sessionReducer,
  },
  devTools: { name: 'garden-shop' },
});

export type RootState = ReturnType<typeof store.getState>;
export type AppDispatch = typeof store.dispatch;

export const selectCartSize = (state: RootState) => state.cart.lines.length;

export { addLine, removeLine, clear as clearCart } from './cart'; //~
export { signedIn, signedOut } from './session'; //~
