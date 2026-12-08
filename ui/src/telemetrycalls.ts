// The calls of a project's telemetry (card 951 O5), apart from `api.ts`: its switch, which answers the key once as it
// makes it (`token`), what its signals are held to, and what is redacted of what they send (card 1122, O8).

import { call } from './api.ts';
import type { Redacted, Redaction, ServiceKeyMade, Setting, Telemetry } from './telemetry.ts';

const at = (project: string) => `/projects/${encodeURIComponent(project)}/telemetry`;
const setting = (project: string) => `/otlp/${encodeURIComponent(project)}`;

export const readTelemetry = (project: string) => call<Telemetry>('GET', at(project));
export const switchTelemetry = (project: string, on: boolean) => call<Telemetry>('PUT', at(project), { on });
export const readSetting = (project: string) => call<{ setting: Setting }>('GET', setting(project)).then((said) => said.setting);
export const keepSetting = (project: string, changed: Partial<Setting>) => call<{ setting: Setting }>('PUT', setting(project), changed).then((said) => said.setting);
// A project's service keys (card 1121): made, the key answered once; withdrawn alone.
export const makeServiceKey = (project: string, service: string) => call<ServiceKeyMade>('POST', `${at(project)}/keys`, { service });
export const withdrawServiceKey = (project: string, service: string) => call<unknown>('DELETE', `${at(project)}/keys/${encodeURIComponent(service)}`);
export const readRedaction = (project: string) =>
  call<{ setting: { redaction: Redaction }; redacted: Redacted }>('GET', setting(project)).then((said) => ({ redaction: said.setting.redaction, redacted: said.redacted }));
export const keepRedaction = (project: string, redaction: Partial<Redaction>) =>
  call<{ setting: { redaction: Redaction } }>('PUT', setting(project), { redaction }).then((said) => said.setting.redaction);
