import { DeviceKind } from "./device-kind";
import { defaults } from "./defaults";
import { Sensor } from "./sensor";
import { Transport } from "./transport";
import { registry } from "./registry";

export type Settings = typeof defaults;

export class Thermostat extends Sensor {
  readonly kind = DeviceKind.Thermostat;
  private settings: Settings = { ...defaults };

  constructor(id: string, private transport: Transport = Transport.local()) {
    super(id);
  }

  async apply(change: Partial<Settings>): Promise<void> {
    this.settings = { ...this.settings, ...change };
    await this.transport.send(this.id, this.settings);
  }
}

registry.add(DeviceKind.Thermostat, Thermostat);

export type AnyDevice = Thermostat | Sensor;
