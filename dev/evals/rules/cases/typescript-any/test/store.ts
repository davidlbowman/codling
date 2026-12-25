import { configureStore, createSlice, type PayloadAction } from '@reduxjs/toolkit'

type Loose = any //~

type Ticket = { id: string; title: string; done: boolean }

const tickets = createSlice({
  name: 'tickets',
  initialState: { all: [] as Ticket[], meta: null as Loose },
  reducers: {
    added(state, action: PayloadAction<Ticket>) {
      state.all.push(action.payload)
    },
    synced(state, action: PayloadAction<{ tickets: Ticket[]; meta: Loose }>) {
      state.all = action.payload.tickets
      state.meta = action.payload.meta
    },
    patched: (state, { payload }: { payload: Array<Partial<Ticket> & { [K in 'was']?: any }> }) => { //~
      for (const change of payload) {
        const ticket = state.all.find((t) => t.id === change.id)
        if (ticket) Object.assign(ticket, change)
      }
    },
  },
})

export const { added, synced, patched } = tickets.actions
export const store = configureStore({ reducer: { tickets: tickets.reducer } })
