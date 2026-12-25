export interface TenantSettings {
  name: string;
  locale: string;
  env: { stage: 'test' | 'live'; region: string };
}

const process = {
  env: new Map<string, TenantSettings>(),
  register(settings: TenantSettings) {
    this.env.set(settings.name, settings);
  },
};

export function register(settings: TenantSettings): void {
  process.register(settings);
}

export function settingsOf(name: string): TenantSettings {
  const settings = process.env.get(name);
  if (!settings) throw new Error(`Unknown tenant ${name}. Is TENANT_NAME set in its environment?`);
  return settings;
}

export const isLive = ({ env }: TenantSettings) => env.stage === 'live';

export const bucketOf = (tenant: TenantSettings) =>
  `${tenant.name}-${tenant.env.region}-${tenant.env.stage}`;
