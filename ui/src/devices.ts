// A fleet's devices as the client is told of them: another device of the fleet as its hub knows it, and this one's
// link to the hub of a fleet it has joined. Apart from `api.ts`, which keeps under its size by it.

/** Another device of the fleet, as this one (its hub) knows it. */
export interface Device {
  name: string;
  connected: boolean;
  since: number | null;
  last_seen: number | null;
  info: {
    version: string;
    os: string;
    arch: string;
    cpus: number;
    load1: number | null;
    free_mem_mb: number;
    free_disk_mb: number | null;
    instances: number;
    services: { name: string; status: string; port: number }[];
  } | null;
  /** The short name of the key it proved when it was let in; none while it is only invited. */
  id: string | null;
  /** When its invitation stops working, while it has yet to use it. */
  invited: number | null;
}
/** This device's link to the hub of a fleet it has joined. */
export interface HubLink {
  url: string;
  /** The short name of the key the hub proves. */
  id: string;
  connected: boolean;
  since: number;
  hub: string | null;
  device: string | null;
  error: string | null;
  failures: number;
  retry_at: number | null;
}
