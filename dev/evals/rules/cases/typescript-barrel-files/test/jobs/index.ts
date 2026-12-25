import { chargeRenewals as chargeRenewalsJob } from './charge-renewals';
import { purgeUploads } from './purge-uploads';
import { sendDigest } from './send-digest';

export type JobName = 'charge-renewals' | 'purge-uploads' | 'send-digest';

export interface Schedule {
  job: JobName;
  cron: string;
}

export const schedules: Schedule[] = [
  { job: 'charge-renewals', cron: '0 4 * * *' },
  { job: 'purge-uploads', cron: '30 2 * * 0' },
  { job: 'send-digest', cron: '0 7 * * 1' },
];

export const handlers: Record<JobName, () => Promise<void>> = {
  'charge-renewals': chargeRenewalsJob,
  'purge-uploads': purgeUploads,
  'send-digest': sendDigest,
};

export const chargeRenewals = chargeRenewalsJob; //?
