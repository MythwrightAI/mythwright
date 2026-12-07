// The sections of Settings by the words their addresses say (`/settings/secrets`, card 984): what an address may
// name after `/settings/`, as the page lists them (`views/settings.tsx`, which draws one for each of these it shows
// its reader). A word that is none of these opens nothing.

export const SETTINGS_SECTIONS = [
  'theme',
  'appearance',
  'keys',
  'code',
  'links',
  'time',
  'following',
  'notifications',
  'views',
  'profile',
  'workspace',
  'people',
  'groups',
  'plan',
  'experiments',
  'elevated',
  'devices',
  'secrets',
  'credentials',
  'logs',
  'files',
  'trash',
] as const;

export type SettingsSection = (typeof SETTINGS_SECTIONS)[number];

/** Words an address may still say that are a part of another section now: Theme is a part of Appearance (card 1053). */
export const SETTINGS_ALIASES: Readonly<Partial<Record<SettingsSection, SettingsSection>>> = { theme: 'appearance' };

/** Whether a word names a section of Settings. */
export const isSettingsSection = (word: string): word is SettingsSection => (SETTINGS_SECTIONS as readonly string[]).includes(word);
