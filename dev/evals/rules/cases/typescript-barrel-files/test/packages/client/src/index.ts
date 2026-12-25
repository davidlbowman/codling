import { ParcelClient } from './client';
import { ParcelError, NotFoundError, RateLimitError } from './errors';

export { ParcelClient, ParcelError, NotFoundError, RateLimitError };

export type { ParcelClientOptions } from './client';
export type {
  Address,
  Label,
  Parcel,
  TrackingEvent,
} from './types';

export { verifyWebhook } from './webhooks';
export * as testing from './testing';

export default ParcelClient;
