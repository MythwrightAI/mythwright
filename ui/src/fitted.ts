// A box of words as tall as what is written in it (the composer's, card 1277), fitted once a frame and with as little
// layout as that takes. Fitting it was writing its height away and reading it back at every key: two layouts of the
// whole page each key, a whole channel's worth beside a long channel, and a key there took more than a frame in a
// slowed browser. Words that only got longer can only make it taller: what they take is read, with the layout the
// frame would do anyway, and the height written only where they took more. Anything else (words taken out, or put in
// over others) lets the height go and reads it again, as it always was.

/** How a box is fitted to words `length` long, last fitted to words `was` long (-1 before it first was). */
export function fitWay(length: number, was: number): 'grown' | 'anew' {
  return was >= 0 && length > was ? 'grown' : 'anew';
}

/** Fits `area` to what is written in it, last fitted to words `was` long; how long they are now, for the next time. */
export function fitTo(area: HTMLTextAreaElement, was: number): number {
  const length = area.value.length;
  if (fitWay(length, was) === 'grown') {
    const tall = area.scrollHeight;
    if (tall > area.clientHeight && area.style.height !== `${tall}px`) area.style.height = `${tall}px`;
    return length;
  }
  area.style.height = 'auto';
  area.style.height = `${area.scrollHeight}px`;
  return length;
}
