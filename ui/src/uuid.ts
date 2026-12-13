/**
 * A random id in the form of a version 4 UUID, wherever the page is served.
 *
 * `crypto.randomUUID` is given only to a secure context: a page served over
 * HTTPS or from this machine. A phone that opens the factory by its address
 * on a private network (plain http to an IP) has no such function, and the
 * call throws. `crypto.getRandomValues` is given to every context, so the id
 * is made from it there, to the same form.
 */
export function randomUuid(source: Random = globalThis.crypto): string {
  if (typeof source.randomUUID === 'function') return source.randomUUID();
  const bytes = source.getRandomValues(new Uint8Array(16));
  bytes[6] = (bytes[6]! & 0x0f) | 0x40; // version 4
  bytes[8] = (bytes[8]! & 0x3f) | 0x80; // the RFC 4122 variant
  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/** What an id is made from: the page's `crypto`, or a stand-in for it. */
export type Random = { getRandomValues(array: Uint8Array<ArrayBuffer>): Uint8Array<ArrayBuffer>; randomUUID?: () => string };
