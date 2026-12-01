// A flow asked to be played in a tab of its own (`?play=<flow>` on a Design
// page's address, `player.new-tab`): read as the client starts, before the
// address bar is made to say the tab that shows (`address.ts`), and taken
// once by the canvas that plays it.

let asked: string | null = typeof location === 'undefined' ? null : new URLSearchParams(location.search).get('play');

/** The flow the address asked to be played, once: none after it is taken. */
export function takePlayAsked(): string | null {
  const one = asked;
  asked = null;
  return one;
}
