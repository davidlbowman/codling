export interface MailSettings {
  host: string;
  port: number;
  secure: boolean;
  from: string;
}

export function mailSettings(): MailSettings {
  const host = process.env.SMTP_HOST; //~
  if (!host) throw new Error('SMTP_HOST is not set');
  return {
    host,
    port: Number(process.env.SMTP_PORT ?? 587), //~
    secure: process.env['SMTP_SECURE'] === 'true', //~
    from: `Boat Club <no-reply@${host}>`,
  };
}

export function describe(settings: MailSettings): string {
  const scheme = settings.secure ? 'smtps' : 'smtp';
  return `${scheme}://${settings.host}:${settings.port}`;
}
