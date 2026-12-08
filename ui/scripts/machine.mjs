// How busy the machine was while a check measured something that the machine's load moves (card 986).
//
// A check of how fast or how cheaply the page does something reads two kinds of figure. Some are counts that are the
// page's alone whatever else runs beside it: frames drawn, threads woken, rows drawn again, how long the page's own
// thread worked on a change (the browser's thread time, which does not run while the thread waits for a processor).
// Those are held always. Others are time as the machine gives it: the gap between two frames, a process's processor
// time a minute from `/proc`. On a busy machine (a train's walk runs some 450 checks beside builds and suites, in a
// work slice held to a quota that stops all of it for the rest of each tenth of a second once spent) those move with
// the machine and not the page: the page's renderer read 63 and 70 ms a minute against 60 with its client the
// release's byte for byte, and a crossing of the rows that never drew a frame late alone drew 48 late beside a train.
// So such a figure is held only where the stretch it was measured over was quiet, and said otherwise, with why.
//
// Quiet is three things over the stretch, each read from what the system counts:
// - the machine: its 1-minute load at the start and the end under a quarter of its processors (`QUIET_LOAD`), and
//   some task waiting for a processor less than a tenth of the time (`/proc/pressure/cpu`, `QUIET_PRESSURE`);
// - the processes measured: their threads waited to run (`/proc/<pid>/task/*/schedstat`, which counts a quota's stops
//   as waiting) less than a tenth as long as they ran (`QUIET_WAITED`).
// `QUIET=1` takes every stretch for quiet and `QUIET=0` none, to try a check both ways.
import { readdir, readFile } from 'node:fs/promises';
import { cpus, loadavg } from 'node:os';

// The load is the whole machine's, so it is set against all its processors, not those a check is held to.
const PROCESSORS = cpus().length;
const LOAD = Number(process.env.QUIET_LOAD ?? PROCESSORS / 4);
const PRESSURE = Number(process.env.QUIET_PRESSURE ?? 0.1);
const WAITED = Number(process.env.QUIET_WAITED ?? 0.1);

/** Every thread's time on a processor and time waiting for one, in ns, of the processes `pids`. */
async function scheduled(pids) {
  let ran = 0;
  let waited = 0;
  for (const pid of pids)
    for (const tid of await readdir(`/proc/${pid}/task`).catch(() => [])) {
      const [on, waiting] = (await readFile(`/proc/${pid}/task/${tid}/schedstat`, 'utf8').catch(() => '0 0')).split(' ').map(Number);
      ran += on || 0;
      waited += waiting || 0;
    }
  return { ran, waited };
}

/** How long, in µs, some task of the machine has waited for a processor since it started: null where it is not said. */
async function pressure() {
  const text = await readFile('/proc/pressure/cpu', 'utf8').catch(() => '');
  const total = text.match(/^some .*total=(\d+)/m)?.[1];
  return total === undefined ? null : Number(total);
}

/** The machine and the processes `pids` as a stretch begins or ends: give two of them to `between`. */
export async function mark(pids = []) {
  return { at: performance.now(), load: loadavg()[0], pressure: await pressure(), threads: await scheduled(pids), pids };
}

/**
 * What a stretch from `a` to `b` was like, and whether it was quiet enough to hold what the machine moves: `quiet`, and
 * `said`, a sentence saying either way what was read.
 */
export function between(a, b) {
  const seconds = (b.at - a.at) / 1000;
  const load = Math.max(a.load, b.load);
  const pressed = a.pressure === null || b.pressure === null ? null : (b.pressure - a.pressure) / 1e6 / Math.max(seconds, 0.001);
  const ran = (b.threads.ran - a.threads.ran) / 1e6;
  const waited = (b.threads.waited - a.threads.waited) / 1e6;
  const share = ran > 0 ? waited / ran : 0;
  const why = [];
  if (load >= LOAD) why.push(`the machine's load was ${load.toFixed(1)}, at least ${LOAD} (a quarter of its ${PROCESSORS} processors)`);
  if (pressed !== null && pressed >= PRESSURE) why.push(`some task waited for a processor ${Math.round(pressed * 100)}% of the time, at least ${Math.round(PRESSURE * 100)}%`);
  if (a.pids.length && share >= WAITED) why.push(`what was measured waited ${Math.round(waited)} ms for a processor as it ran ${Math.round(ran)} ms, at least ${Math.round(WAITED * 100)}% of that`);
  const forced = process.env.QUIET;
  const quiet = forced === '1' ? true : forced === '0' ? false : why.length === 0;
  const read = `load ${load.toFixed(1)} of ${PROCESSORS} processors, ${pressed === null ? 'no pressure said' : `a task waiting ${Math.round(pressed * 100)}% of the time`}${a.pids.length ? `, what was measured waiting ${Math.round(waited)} ms as it ran ${Math.round(ran)} ms` : ''}`;
  const said = quiet
    ? `quiet enough to hold (${read}${forced === '1' ? '; QUIET=1' : ''})`
    : `said and not held, the machine's and not the page's: ${forced === '0' ? 'QUIET=0' : why.join('; ')}`;
  return { quiet, said, seconds, load, pressure: pressed, ran, waited };
}

/** The renderer processes of the browser this script started: a renderer is a child of the browser, which is ours. */
export async function renderers() {
  const parentOf = async (pid) => Number((await readFile(`/proc/${pid}/stat`, 'utf8').catch(() => '')).split(') ')[1]?.split(' ')[1] ?? 0);
  const found = [];
  for (const pid of await readdir('/proc')) {
    if (!/^\d+$/.test(pid)) continue;
    const line = await readFile(`/proc/${pid}/cmdline`, 'utf8').catch(() => '');
    if (!line.includes('--type=renderer')) continue;
    let up = Number(pid);
    for (let step = 0; step < 8 && up > 1; step += 1) {
      up = await parentOf(up);
      if (up === process.pid) {
        found.push(Number(pid));
        break;
      }
    }
  }
  return found;
}
