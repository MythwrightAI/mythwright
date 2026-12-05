// A component drawn again only when what it is given changes (card 957): what `preact/compat`'s `memo` did, without
// compat, whose hook on every element cost about a tenth of every drawing (card 955).
import { createElement } from 'preact';
import type { ComponentType, FunctionComponent } from 'preact';

/** Whether two sets of props differ, by each value's identity. */
export function differs(a: Record<string, unknown>, b: Record<string, unknown>): boolean {
  for (const key in a) if (key !== '__source' && !(key in b)) return true;
  for (const key in b) if (key !== '__source' && a[key] !== b[key]) return true;
  return false;
}

/** `drawn`, drawn again only when its props differ (`same` says when two are the same, where given). */
export function memo<P extends object>(drawn: ComponentType<P>, same?: (was: P, now: P) => boolean): FunctionComponent<P> {
  function Memoed(this: { props: P; shouldComponentUpdate?: (next: P) => boolean }, props: P) {
    this.shouldComponentUpdate = (next: P) => (same ? !same(this.props, next) : differs(this.props as Record<string, unknown>, next as Record<string, unknown>));
    return createElement(drawn as ComponentType<P>, props);
  }
  Memoed.displayName = `Memo(${drawn.displayName ?? drawn.name})`;
  return Memoed as unknown as FunctionComponent<P>;
}
