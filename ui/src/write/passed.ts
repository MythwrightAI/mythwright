// A key the block editor had nothing to do with, said as such to the page
// round it. ProseMirror keeps the browser from doing anything with Escape
// wherever it is pressed in the editor (`captureKeyDown`), whether or not
// something in the editor used it (a picker put away, a block's grip), so
// that the page cannot tell by `defaultPrevented` whether it is its own: a
// topic's page leaves writing on an Escape the editor passed on
// (`views/topicheld.tsx`). Nothing here is of the editor itself, so that the
// page can ask without loading it.

const passed = new WeakSet<Event>();

/** Says that nothing in the editor used `event`. */
export function passOn(event: Event): void {
  passed.add(event);
}

/** Whether the editor passed `event` on, having used none of it. */
export function wasPassed(event: Event): boolean {
  return passed.has(event);
}
