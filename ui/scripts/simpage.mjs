// A page that follows the protocol a page in a frame is played by keys in
// (`ui/src/simproto.ts`, `docs/working/visuals.md`), as the checks of
// visuals use it: a visual a stand-in agent answers with, or a sandbox of a
// project's. It is told by the page around it, answers every message with
// its state, says it again as it changes by itself, and answers its own keys.

/** A page that follows the protocol, with `steps` steps and the `speeds` it has; one `timed` says how far through it is too. It answers its own keys. */
export const simPage = (id, title, steps, speeds, timed) => `<!doctype html><meta charset="utf-8"><title>${title}</title>
<style>body{margin:0;font:14px sans-serif;background:#16181d;color:#e8e8e8}@media (prefers-color-scheme: light){body{background:#fff;color:#111}}#said{margin:12px}</style>
<p id="said">${title}</p>
<script>
const K = ${JSON.stringify(id)}, STEPS = ${steps}, SPEEDS = ${JSON.stringify(speeds)}, TIMED = ${timed};
let playing = false, step = 1, speed = SPEEDS[0], at = 0;
const state = () => Object.assign({ playing, step, steps: STEPS, speed, speeds: SPEEDS, n: 40 }, TIMED ? { at } : {});
const tell = (to) => {
  document.getElementById('said').textContent = ${JSON.stringify(title)} + ': ' + JSON.stringify(state());
  (to || parent).postMessage({ [K]: 'sim', state: state() }, '*');
};
const DO = {
  toggle: () => { playing = !playing; }, play: () => { playing = true; }, pause: () => { playing = false; },
  step: () => { playing = false; step = Math.min(STEPS, step + 1); },
  next: () => { step = Math.min(STEPS, step + 1); }, prev: () => { step = Math.max(1, step - 1); },
  restart: () => { step = 1; at = 0; },
  speed: (v) => { speed = SPEEDS.includes(v) ? v : SPEEDS[(SPEEDS.indexOf(speed) + 1) % SPEEDS.length]; },
  seek: (v) => { at = Math.max(0, Math.min(1, Number(v) || 0)); },
};
addEventListener('message', (e) => {
  const d = e.data;
  if (!d || d[K] !== 'sim' || e.source !== parent) return;
  if (typeof d.do === 'string' && Object.prototype.hasOwnProperty.call(DO, d.do)) DO[d.do](d.value);
  tell(e.source);
});
const KEYS = { ' ': 'toggle', '.': 'step', n: 'next', p: 'prev', r: 'restart' };
addEventListener('keydown', (e) => { const w = KEYS[e.key]; if (!w) return; e.preventDefault(); DO[w](); tell(); });
// Said again as it changes by itself: how far through, while it plays.
setInterval(() => { if (playing && TIMED && at < 1) { at = Math.min(1, at + 0.002 * speed); tell(); } }, 250);
</script>`;

