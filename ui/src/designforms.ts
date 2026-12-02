// Forms, as the daemon has them (`design::forms`), sentence for sentence
// (`designsitecases.json`): what a form's nodes may say, and what is wrong
// with what is sent, each field named by its label. The published page's
// script says the same sentences (`design::publish::SCRIPT`).

import type { Json } from './designvalues.ts';
import { isMapping, isName, shown } from './designvalues.ts';

export const FORM_KINDS = ['form', 'input', 'select', 'checkbox', 'submit'] as const;
export const FIELD_KINDS = ['input', 'select', 'checkbox'];
export const MOST_OPTIONS = 100;
export const LONGEST = 100_000;
export const SENT = 'Thank you: it was sent.';

/** Whether `pattern` is one the factory reads too: matched against the whole of a value. */
export function patternOf(pattern: string): RegExp | null {
  try {
    return new RegExp(`^(?:${pattern})$`, 'u');
  } catch {
    return null;
  }
}

export const isAddress = (url: string): boolean => ['https://', 'http://'].some((start) => url.length > start.length && url.startsWith(start)) && !/[\s\p{Cc}<>"\\]/u.test(url);
const isTableName = (name: string): boolean => name.length <= 64 && /^[a-z][a-z0-9-]*$/.test(name);

/** Why a form's prop `key` of `value` may not be said: null where it may; `undefined` where it is text, checked as any node's. */
export function formPropWrong(id: string, kind: string, key: string, value: Json): string | null | undefined {
  switch (key) {
    case 'required':
      return typeof value === 'boolean' ? null : `\`${id}\`'s \`required\` is \`true\` or \`false\`.`;
    case 'minLength':
    case 'maxLength':
      return typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= LONGEST ? null : `\`${id}\`'s \`${key}\` is a whole number from 0 to ${LONGEST}.`;
    case 'options':
      return Array.isArray(value) && value.length > 0 && value.length <= MOST_OPTIONS && value.every((one) => typeof one === 'string')
        ? null
        : `\`${id}\`'s \`options\` is a list of one to ${MOST_OPTIONS} choices, each text.`;
    case 'pattern':
      if (typeof value !== 'string') return `\`${id}\`'s \`pattern\` is text.`;
      return patternOf(value) ? null : `\`${id}\`'s \`pattern\` is \`${value}\`, which is no pattern: write one a browser reads, like \`[A-Z]{2}[0-9]+\`.`;
    case 'name':
      return typeof value === 'string' && isName(value) ? null : `\`${id}\`'s \`name\` is \`${shown(value)}\`, which is no name: a name is letters, digits, \`-\` and \`_\`.`;
    case 'url':
      if (kind !== 'form') return undefined;
      return typeof value === 'string' && isAddress(value) ? null : `\`${id}\` is sent to \`${shown(value)}\`, which is no address: a form is sent to an \`https://\` or \`http://\` address.`;
    case 'table':
      if (kind !== 'form') return undefined;
      return typeof value === 'string' && isTableName(value) ? null : `\`${id}\` is kept in \`${shown(value)}\`, which is no table's name: a table is called by small letters, digits and \`-\`.`;
  }
  return undefined;
}

/** Why a form or a field is not right as a whole: its name, and lengths something can be. */
export function formPropsWrong(id: string, kind: string, props: Record<string, Json>): string | null {
  if (!('name' in props)) return `\`${id}\` is a ${kind} with no \`name\`: say what it is called when it is sent.`;
  const [least, most] = [props.minLength, props.maxLength];
  if (typeof least === 'number' && typeof most === 'number' && least > most) return `\`${id}\` asks for ${least} letters at least and ${most} at most, which nothing is.`;
  return null;
}

export interface Field {
  kind: string;
  name: string;
  label: string;
  props: Record<string, Json>;
}

/** The field a node is, where it is one. */
export function fieldOf(node: unknown): Field | null {
  if (!isMapping(node) || typeof node.kind !== 'string' || !FIELD_KINDS.includes(node.kind) || !isMapping(node.props)) return null;
  const props = node.props as Record<string, Json>;
  if (typeof props.name !== 'string') return null;
  const label = typeof props.label === 'string' && props.label.trim() !== '' ? props.label.trim() : props.name;
  return { kind: node.kind, name: props.name, label, props };
}

/** The fields of a form, in the order they come in it. */
export function fieldsIn(node: unknown, into: Field[] = []): Field[] {
  const field = fieldOf(node);
  if (field) into.push(field);
  if (isMapping(node) && Array.isArray(node.children)) for (const child of node.children) fieldsIn(child, into);
  return into;
}

export function isEmail(text: string): boolean {
  const at = text.indexOf('@');
  if (at < 1) return false;
  const place = text.slice(at + 1);
  return !place.includes('@') && place.includes('.') && !place.startsWith('.') && !place.endsWith('.') && !/[\s\p{Cc}]/u.test(text);
}

const NUMBER = /^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/;
const letters = (n: number): string => (n === 1 ? '1 letter' : `${n} letters`);

/** What is wrong with what is sent for `field` (null: nothing sent), or null: one sentence naming it by its label. */
export function fieldWrong(field: Field, sent: string | null): string | null {
  const { label, props } = field;
  const required = props.required === true;
  const value = sent ?? '';
  if (field.kind === 'checkbox') return required && value === '' ? `Tick ${label}.` : null;
  if (value.trim() === '') return required ? `Fill in ${label}.` : null;
  if (field.kind === 'select') return Array.isArray(props.options) && props.options.includes(value) ? null : `${label} is one of the choices given.`;
  const count = [...value].length;
  if (props.type === 'email' && !isEmail(value.trim())) return `${label} is no email address: write it like name@example.com.`;
  if (props.type === 'number' && !NUMBER.test(value.trim())) return `${label} is a number.`;
  if (typeof props.minLength === 'number' && count < props.minLength) return `${label} is ${letters(props.minLength)} at least.`;
  if (typeof props.maxLength === 'number' && count > props.maxLength) return `${label} is ${letters(props.maxLength)} at most.`;
  const pattern = typeof props.pattern === 'string' ? patternOf(props.pattern) : null;
  if (pattern && !pattern.test(value)) return `${label} is not written as it is asked for.`;
  return null;
}

/** What is wrong with what is sent for each field, its name and the sentence, in the order of the fields. */
export const validate = (fields: Field[], sent: Record<string, Json>): [string, string][] =>
  fields.flatMap((field) => {
    const value = sent[field.name];
    const why = fieldWrong(field, typeof value === 'string' ? value : null);
    return why === null ? [] : [[field.name, why] as [string, string]];
  });
