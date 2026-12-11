// The calls of a project's telemetry (card 951 O5), apart from `api.ts`: its switch, which answers the key once as it
// makes it (`token`), what its signals are held to, what is redacted of what they send (card 1122, O8), and what is
// captured of it (card 1120, O6).

import { call, shown } from './api.ts';
import type { Capture, Captured, KeptKey, Redacted, Redaction, ServiceKeyMade, Setting, Telemetry } from './telemetry.ts';

const at = (project: string) => `/projects/${encodeURIComponent(project)}/telemetry`;
const setting = (project: string) => `/otlp/${encodeURIComponent(project)}`;

export const readTelemetry = (project: string) => call<Telemetry>('GET', at(project));
export const switchTelemetry = (project: string, on: boolean) => call<Telemetry>('PUT', at(project), { on });
export const readSetting = (project: string) => call<{ setting: Setting }>('GET', setting(project)).then((said) => said.setting);
// The whole of it: the setting, and the least severe log kept as it comes, as the project's logs tables ask (card 1206).
export const readSettingWhole = (project: string) => call<{ setting: Setting; floor?: string }>('GET', setting(project));
export const keepSetting = (project: string, changed: Partial<Setting>) => call<{ setting: Setting }>('PUT', setting(project), changed).then((said) => said.setting);
// A project's service keys (card 1121): made, the key answered once; withdrawn alone.
export const makeServiceKey = (project: string, service: string) => call<ServiceKeyMade>('POST', `${at(project)}/keys`, { service });
export const withdrawServiceKey = (project: string, service: string) => call<unknown>('DELETE', `${at(project)}/keys/${encodeURIComponent(service)}`);
export const readRedaction = (project: string) =>
  call<{ setting: { redaction: Redaction }; redacted: Redacted }>('GET', setting(project)).then((said) => ({ redaction: said.setting.redaction, redacted: said.redacted }));
export const keepRedaction = (project: string, redaction: Partial<Redaction>) =>
  call<{ setting: { redaction: Redaction } }>('PUT', setting(project), { redaction }).then((said) => said.setting.redaction);
// What is captured (card 1120): its setting and what it holds; a window of a signal downloaded by the browser itself,
// streamed into a file; a window read again, said done by `otlp.captured.read`.
export const readCaptured = (project: string) => call<{ captured: Captured }>('GET', setting(project)).then((said) => said.captured);
export const keepCapture = (project: string, capture: Partial<Capture>) =>
  call<{ setting: { capture: Capture } }>('PUT', setting(project), { capture }).then((said) => said.setting.capture);
export const readAgain = (project: string, from?: number, to?: number) => call<unknown>('POST', `${at(project)}/captured/again`, { from, to });
export function capturedAddress(project: string, signal: string, from?: number, to?: number): string {
  const window = `${from === undefined ? '' : `&from=${from}`}${to === undefined ? '' : `&to=${to}`}`;
  return shown(`/api${at(project)}/captured?signal=${signal}${window}`);
}

// A key kept in one of the project's environments (card 1183): the names of those there are, then its secret, marked
// for the environment's builder, before the variables beside it, so nothing is set where the secret is refused.
const environments = (project: string) => `/projects/${encodeURIComponent(project)}/environments`;
export const readEnvironmentNames = (project: string) =>
  call<{ environments: { name: string }[] }>('GET', environments(project)).then((said) => said.environments.map((one) => one.name));
export async function keepKeyIn(project: string, environment: string, kept: KeptKey): Promise<void> {
  const at = `${environments(project)}/${encodeURIComponent(environment)}`;
  await call('PUT', `${at}/secrets/${encodeURIComponent(kept.secret.name)}`, { value: kept.secret.value, builder: kept.secret.builder });
  for (const [name, value] of Object.entries(kept.vars)) await call('PUT', `${at}/vars/${encodeURIComponent(name)}`, { value });
}
