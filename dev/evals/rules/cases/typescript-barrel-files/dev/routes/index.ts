import { Router } from "express";
import { bookingsRouter } from "./bookings";
import { guestsRouter } from "./guests";
import { roomsRouter } from "./rooms";
import { requireStaff } from "../middleware/require-staff";

export const routes = Router();

routes.use("/bookings", bookingsRouter);
routes.use("/rooms", roomsRouter);

// Guests hold personal data, so only staff may see them.
routes.use("/guests", requireStaff, guestsRouter);

routes.get("/healthz", (_req, res) => {
	res.json({ ok: true });
});
