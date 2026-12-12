// The quiet screen as the client starts, and while the daemon is started again under an open page (card 869,
// `src/booting.ts`, `src/views/restarting.tsx`), read by what the page draws, never by a wait for a time.
//
//   DAEMON=../target/debug/factory node scripts/booting.mjs [out-dir]
//
// The page reaches the daemon through something in front of it, which can hold the first thing the client asks
// (`/api/meta`) and stand for a daemon that is away. A start as it comes: the screen, where it is seen at all, only
// once loading has taken 400 ms, and gone once the first view is drawn. A start held: the screen comes, the mark alone
// in the words' faint grey on the theme's ground over the whole window, still (card 987): nothing in it animated or
// turning, its strokes where they were a moment later. The animation kept ready for it (`booting.ts`) is then asked
// for as it would go in, the check setting `data-animate` itself, since nothing does today: card 974's calm wave
// through its strokes, each a sine of 1.6 s by transform and opacity, a third of a turn apart, none with less movement
// (three moments of it in `booting-wave-*.png`), stopped as it fades. Let go, it fades out and the
// sign-in is there. Signed in, the daemon is stopped and started again on the same data:
// the same screen over the page, saying it waits for the daemon, and once the events arrive again it fades out, the
// page signed in as it was and answering a press. The start's screen goes as a slight, calm fade (card 938): about 300 ms,
// easing out, nothing of the page under it moving meanwhile. Where less movement is asked for, it goes by a shorter
// fade of about 120 ms, never a cut. As it goes it takes no press (card 1322): its fade held, a press on the
// password's field lands there. Come part of the way, it goes in that part of 300 ms.
//
// Each fade is read as it is meant, from the page's own start, by the screen's own animation and its timeline: when it
// began and ended, its timing, and its opacity at each step of its time (card 986). The frames the page drew while a
// fade ran are held too, never fainter going in nor brighter going out, but they are not counted on: on a busy machine
// the page may draw no frame at all between a 260 ms fade's first and last (train 133 sampled the start's fade in only
// once it was whole), which is the machine's and not the page's. It says, of each fade, what its animation drew and
// how many frames of it were drawn. The environment variables are those of walkthrough.mjs.
import { execFile, spawn } from 'node:child_process';
import { mkdir, readdir, rm } from 'node:fs/promises';
import { createServer, request } from 'node:http';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { promisify } from 'node:util';
import { chromium } from 'playwright-core';
import { endsWithThis } from './ends.mjs';
import { saysWhere } from './where.ts';

const run = promisify(execFile);
const out = resolve(process.argv[2] ?? 'shots');
const binary = resolve(process.env.DAEMON ?? '../target/debug/factory');
const repo = resolve('..');
const own = `booting-${process.pid}`;
const data = join(out, `${own}-data`);
const home = join(out, `${own}-home`);
const scheme = process.env.SCHEME ?? 'dark';

await mkdir(out, { recursive: true });
for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
await mkdir(home, { recursive: true });
const env = { ...process.env, HOME: home, XDG_CONFIG_HOME: join(home, 'config'), XDG_DATA_HOME: join(home, 'share') };
/** A daemon on the check's data, and where it answers. */
const started = async () => {
  const one = spawn(binary, ['serve', '--workspace', 'off', '--data', data, '--listen', '127.0.0.1:0', '--adapter', 'builtin'], { cwd: repo, env, stdio: ['ignore', 'pipe', 'inherit'] });
  endsWithThis(one);
  return { one, at: new URL(await saysWhere(one)) };
};
const stopped = async (one) => {
  if (one.exitCode !== null || one.signalCode !== null) return;
  const gone = new Promise((ended) => one.on('exit', ended));
  one.kill('SIGTERM');
  await gone;
};
let daemon = await started();
const cli = (...args) => run(binary, [...args, '--url', daemon.at.origin], { cwd: repo, env });

// In front of the daemon: everything goes through, but what the client asks first is held while `holding`, and while
// there is no daemon (`daemon.at` null) everything is refused as a daemon that is away refuses it.
let holding = false;
const held = [];
const streams = new Set();
const onward = (asked, answer) => {
  if (!daemon.at) return void asked.socket.destroy();
  const going = request({ host: daemon.at.hostname, port: daemon.at.port, path: asked.url, method: asked.method, headers: asked.headers }, (came) => {
    answer.writeHead(came.statusCode ?? 502, came.headers);
    came.pipe(answer);
  });
  going.on('error', () => answer.destroy());
  asked.pipe(going);
};
const front = createServer((asked, answer) => {
  if (asked.url?.startsWith('/api/events')) {
    streams.add(asked.socket);
    asked.socket.on('close', () => streams.delete(asked.socket));
  }
  if (holding && asked.url?.startsWith('/api/meta')) return void held.push([asked, answer]);
  onward(asked, answer);
});
await new Promise((listening) => front.listen(0, '127.0.0.1', listening));
const pageAt = `http://127.0.0.1:${front.address().port}`;
const letGo = () => {
  holding = false;
  for (const [asked, answer] of held.splice(0)) onward(asked, answer);
};

let failed = null;
let browser = null;
const pages = [];
try {
  await cli('register', '--email', 'ada@example.com', '--name', 'Ada', '--password', 'correct horse');

  const cache = `${homedir()}/.cache/ms-playwright`;
  const shells = (await readdir(cache)).filter((entry) => entry.startsWith('chromium_headless_shell')).sort();
  browser = await chromium.launch({
    executablePath: process.env.BROWSER ?? `${cache}/${shells.at(-1)}/chrome-headless-shell-linux64/chrome-headless-shell`,
    args: (process.env.BROWSER_FLAGS ?? '').split(' ').filter(Boolean),
    env: process.env.BROWSER_LIBS ? { ...process.env, LD_LIBRARY_PATH: process.env.BROWSER_LIBS } : process.env,
  });
  const problems = [];
  const expect = (what, ok) => {
    if (!ok) throw new Error(`expected ${what}`);
  };
  /** A page whose every frame from its first notes the screens' opacity (`window.screens`), from when it began. */
  const opened = async (how = {}) => {
    const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, colorScheme: scheme, ...how });
    await context.addInitScript(() => {
      window.screens = [];
      // Each screen's fade as its own animation says it, not as the frames that happened to be drawn while it ran: on a
      // busy machine the page may draw no frame at all between a fade's first and last. The start's fade in is the
      // `booting-in` of `booting.css`, noted as the page begins (`window.came`); a fade out is the one `goes` begins as it
      // marks the screen `.booting-going` (`window.fades`), noted in the same task, with its keyframes, its timing, what
      // else moved then, when it began and ended on the page's timeline, and when the screen was taken away.
      window.fades = [];
      // A transition of a hundredth of a millisecond, which is how the page does without movement where less is asked for
      // (a field given the keyboard as it is drawn), is over by the next frame and draws nothing between: it moves nothing.
      const othersNow = () =>
        document.getAnimations().filter((one) => {
          const target = one.effect?.target;
          return target && !target.closest?.('#booting, .booting-again') && one.playState === 'running' && Number(one.effect.getTiming().duration) > 1;
        });
      const stillOthers = () => othersNow().length;
      // Which they are, where any are, for whoever reads a failure: each animation or transition and what it moves.
      const whichOthers = () =>
        othersNow().map((one) => `${one.animationName ?? one.transitionProperty ?? 'script'} ${one.effect?.getTiming().duration} on ${one.effect.target.tagName.toLowerCase()}.${[...one.effect.target.classList].join('.')}`);
      // The mark's wave: an animation of its strokes by keyframes. A transition the screen's attributes set going moves nothing.
      const wavingIn = (screen) => [...screen.querySelectorAll('svg > path')].some((path) => path.getAnimations().some((one) => one.animationName && one.playState === 'running'));
      /** What a fade's own keyframes and timing draw at each of `n` steps of its time: its opacity, read off a twin of it
       *  on the page's timeline, paused and set to each time in turn (nothing drawn by it). */
      const shapeOf = (effect, n = 40) => {
        const frames = effect.getKeyframes().map((one) => ({ offset: one.computedOffset, opacity: one.opacity }));
        const timing = effect.getTiming();
        const twin = new Animation(new KeyframeEffect(null, frames, { ...timing, delay: 0, fill: 'both' }), document.timeline);
        twin.pause();
        const from = Number(frames[0]?.opacity);
        const to = Number(frames.at(-1)?.opacity);
        const shape = [];
        for (let step = 0; step <= n; step += 1) {
          twin.currentTime = (Number(timing.duration) * step) / n;
          shape.push(Math.round((from + (to - from) * Number(twin.effect.getComputedTiming().progress)) * 1000) / 1000);
        }
        twin.cancel();
        return shape;
      };
      const noteGoing = (screen) => {
        if (screen.__noted) return;
        screen.__noted = true;
        const fade = screen.getAnimations().find((one) => !one.animationName && one.effect?.getKeyframes().some((frame) => 'opacity' in frame));
        const one = { screen: screen.id === 'booting' ? 'start' : 'again', at: Math.round(performance.now()), others: stillOthers(), which: whichOthers(), waving: wavingIn(screen), found: Boolean(fade) };
        window.fades.push(one);
        if (!fade) return;
        const timing = fade.effect.getTiming();
        Object.assign(one, { duration: Number(timing.duration), easing: timing.easing, from: Number(fade.effect.getKeyframes()[0]?.opacity), to: Number(fade.effect.getKeyframes().at(-1)?.opacity), shape: shapeOf(fade.effect) });
        fade.ready.then(() => (one.began = Math.round(Number(fade.startTime))));
        fade.finished.then(
          () => Object.assign(one, { ended: Math.round(Number(document.timeline.currentTime)), othersEnded: stillOthers() }),
          () => (one.cancelled = true),
        );
        screen.__fade = one;
      };
      new MutationObserver((changes) => {
        for (const change of changes) {
          if (change.type === 'attributes' && change.target.classList?.contains('booting-going')) noteGoing(change.target);
          for (const gone of change.removedNodes ?? [])
            for (const screen of gone.nodeType === 1 ? [gone, ...gone.querySelectorAll('.booting')].filter((one) => one.matches('.booting')) : [])
              if (screen.__fade) screen.__fade.gone = Math.round(Number(document.timeline.currentTime));
        }
      }).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });
      const frame = () => {
        // The start's fade in, as the page has it from its first frame: when its animation began on the page's timeline
        // (whose zero is the page's start) and the delay before it shows anything.
        const first = document.getElementById('booting')?.getAnimations().find((one) => one.animationName === 'booting-in');
        if (first && first.startTime !== null && !window.came) {
          const timing = first.effect.getTiming();
          window.came = { began: Number(first.startTime), delay: Number(timing.delay), duration: Number(timing.duration) };
        }
        const [start, again] = [document.getElementById('booting'), document.querySelector('.booting-again')];
        const seen = (one) => (one ? Number(getComputedStyle(one).opacity) : null);
        // Anything animated that is not a screen: what is under it does not move or scale as it goes.
        const others = document.getAnimations().filter((one) => {
          const target = one.effect?.target;
          return target && !target.closest?.('#booting, .booting-again') && one.playState === 'running';
        }).length;
        // Whether the mark's wave goes on while the screen goes, which it should not.
        const waving = [...document.querySelectorAll('.booting-going svg > path')].some((path) => path.getAnimations().some((one) => one.playState === 'running'));
        window.screens.push({ t: Math.round(performance.now()), start: seen(start), again: seen(again), drawn: Boolean(document.querySelector('.shell, .auth, form')), others, waving });
        requestAnimationFrame(frame);
      };
      requestAnimationFrame(frame);
    });
    const page = await context.newPage();
    pages.push(page);
    page.on('pageerror', (err) => problems.push(err.message));
    return page;
  };
  const framesOf = (page) => page.evaluate(() => window.screens);
  /**
   * A screen's fade in as its own animation draws it (`booting-in`), however few frames the page drew while it ran: its
   * timing, when it began on the page's timeline, and its opacity at each eighth of its time, read by setting the
   * animation to each time in turn and back to its end within one task, so that no frame is drawn of it meanwhile.
   */
  const fadeInOf = (page, selector) =>
    page.evaluate((selector) => {
      const screen = document.querySelector(selector);
      const one = screen?.getAnimations().find((each) => each.animationName === 'booting-in');
      if (!one) return null;
      const timing = one.effect.getTiming();
      const at = [];
      for (let step = 0; step <= 8; step += 1) {
        one.currentTime = Number(timing.delay) + (Number(timing.duration) * step) / 8;
        at.push(Math.round(Number(getComputedStyle(screen).opacity) * 1000) / 1000);
      }
      one.finish();
      return { began: Math.round(Number(one.startTime)), delay: Number(timing.delay), duration: Number(timing.duration), easing: one.effect.getKeyframes()[0]?.easing ?? timing.easing, at, after: Number(getComputedStyle(screen).opacity) };
    }, selector);
  /** Holds a fade in read by `fadeInOf`: an animation of some 260 ms from nothing to whole, never fainter as it goes. */
  const fadesIn = (fade, what, frames) => {
    const said = JSON.stringify(fade);
    expect(`${what} fading in by an animation of its own (booting-in): ${said}`, fade !== null);
    expect(`${what} fading in from nothing to whole, never fainter as its time goes, by its own animation: ${said}`, fade.at[0] <= 0.001 && fade.at.at(-1) >= 0.999 && fade.after >= 0.999 && fade.at.every((one, at) => at === 0 || one >= fade.at[at - 1] - 0.001));
    expect(`${what} fading, not cut in: some of its time between nothing and whole, over at least 150 ms: ${said}`, fade.at.some((one) => one > 0.001 && one < 0.999) && fade.duration >= 150);
    console.log(`${what} faded in by its own animation: ${fade.duration} ms ${fade.easing}, after ${fade.delay} ms, begun at ${fade.began} ms of the page's time; its opacity each eighth of the way ${fade.at.join(' ')}; ${frames} frames of it drawn`);
  };
  /** Holds a fade out noted as `goes` began it: from where the screen stood to nothing, over `about` ms (within a fifth),
   *  easing out, run its whole time before the screen was taken away, nothing else moving as it began or ended. */
  const fadesOut = (fade, what, about, frames, easesOut = false) => {
    const said = JSON.stringify(fade);
    expect(`${what} going by a fade of its own: ${said}`, fade && fade.found && !fade.cancelled);
    expect(`${what} fading from where it stood to nothing, never brighter as its time goes: ${said}`, fade.to <= 0.001 && Math.abs(fade.shape[0] - fade.from) <= 0.001 && fade.shape.every((one, at) => at === 0 || one <= fade.shape[at - 1] + 0.001));
    expect(`${what} fading over about ${about} ms, got ${fade.duration} ms: ${said}`, Math.abs(fade.duration - about) <= about / 5);
    expect(`${what} fading, never a cut: some of its time between whole and gone: ${said}`, fade.shape.some((one) => one > 0.001 && one < fade.from - 0.001));
    expect(`${what} run its whole time on the page's timeline before the screen was taken away: ${said}`, fade.began !== undefined && fade.ended - fade.began >= fade.duration - 1 && fade.gone !== undefined && fade.gone >= fade.began + fade.duration - 1);
    expect(`nothing of the page moving under ${what} as it began or ended: ${said}`, fade.others === 0 && fade.othersEnded === 0);
    expect(`the mark's wave stopped as ${what} began: ${said}`, !fade.waving);
    if (easesOut) {
      // Easing out: most of it goes early, so over the first half of its time it is on the whole fainter than a
      // straight line from where it stood to nothing, by its own timing.
      const half = fade.shape.slice(0, Math.floor(fade.shape.length / 2) + 1);
      const mean = half.reduce((sum, one) => sum + one, 0) / half.length;
      const straight = half.reduce((sum, _, at) => sum + fade.from * (1 - at / (fade.shape.length - 1)), 0) / half.length;
      expect(`${what} easing out, its first half fainter than a straight line's (${straight.toFixed(3)}), got ${mean.toFixed(3)}: ${said}`, mean < straight - 0.02);
    }
    console.log(`${what} faded out by its own animation: ${fade.duration} ms ${fade.easing} from ${fade.from}, run from ${fade.began} to ${fade.ended} ms of the page's time and taken away at ${fade.gone}; ${frames} frames of it drawn`);
  };
  /** The fade of `screen` that `goes` began after the `seen`th, once it has ended and the screen is gone. */
  const goneFade = async (page, screen, seen) => {
    const done = ([screen, seen]) => {
      const one = window.fades.filter((each) => each.screen === screen)[seen];
      return Boolean(one && (one.cancelled || !one.found || ('ended' in one && 'gone' in one)));
    };
    await page.waitForFunction(done, [screen, seen], { timeout: 30000 }).catch(() => undefined);
    return page.evaluate(([screen, seen]) => window.fades.filter((one) => one.screen === screen)[seen] ?? null, [screen, seen]);
  };
  const fadesSeen = (page, screen) => page.evaluate((screen) => window.fades.filter((one) => one.screen === screen).length, screen);
  /** How the screen `selector` is drawn: its box, its ground and the mark's colour, the theme's ground and faint and accent, its words, whether anything turns. */
  const lookOf = (page, selector) =>
    page.evaluate((selector) => {
      const screen = document.querySelector(selector);
      const probe = document.createElement('span');
      document.body.append(probe);
      const colour = (token) => ((probe.style.color = `var(${token})`), getComputedStyle(probe).color);
      const tokens = { groundToken: colour('--bg0'), faint: colour('--faint'), accent: colour('--accent') };
      probe.remove();
      const box = screen.getBoundingClientRect();
      return {
        box: [box.left, box.top, box.width, box.height],
        window: [innerWidth, innerHeight],
        ground: getComputedStyle(screen).backgroundColor,
        mark: getComputedStyle(screen.querySelector('svg')).fill,
        ...tokens,
        // What it says beside the lines it says one at a time under the mark (`#booting-lines`, card 1310, held by
        // `bootinglines.mjs`), which come and go by their opacity alone and move nothing.
        words: [...screen.childNodes].filter((one) => one.id !== 'booting-lines').map((one) => one.textContent).join('').trim(),
        // Anything going round and round, and anything at all of the mark's strokes: still unless an animation is asked for.
        turning: screen.getAnimations({ subtree: true }).some((one) => one.effect.getComputedTiming().iterations === Infinity && one.animationName !== 'booting-wave' && one.animationName !== 'booting-line'),
        moving: screen.getAnimations({ subtree: true }).filter((one) => one.effect?.target !== screen && one.animationName !== 'booting-line').length,
        // The wave through the mark's strokes: each stroke's, its time, what it changes and where in its turn it is.
        wave: [...screen.querySelectorAll('svg > path')].map((path) => {
          const one = path.getAnimations().find((each) => each.animationName === 'booting-wave');
          if (!one) return null;
          const timing = one.effect.getComputedTiming();
          const changes = [...new Set(one.effect.getKeyframes().flatMap((frame) => Object.keys(frame).filter((key) => !['offset', 'computedOffset', 'easing', 'composite'].includes(key))))];
          return { duration: timing.duration, direction: timing.direction, iterations: timing.iterations, changes, at: (Number(one.currentTime) - Number(timing.delay)) % 1600, state: one.playState };
        }),
        z: getComputedStyle(screen).zIndex,
      };
    }, selector);
  /**
   * Holds a screen's look: the whole window, the theme's ground, the mark in the faint grey, nothing turning, no accent;
   * and the mark still (card 987), or, where `animated` (the check set `data-animate`), card 974's wave through it.
   */
  const quiet = (look, words, what, animated = false) => {
    const said = JSON.stringify(look);
    expect(`${what} over the whole window: ${said}`, look.box[0] === 0 && look.box[1] === 0 && look.box[2] === look.window[0] && look.box[3] === look.window[1]);
    expect(`${what}: on the theme's ground, the mark in its faint grey, never the accent: ${said}`, look.ground === look.groundToken && look.mark === look.faint && look.mark !== look.accent);
    expect(`${what} saying ${JSON.stringify(words)}: ${said}`, look.words === words);
    expect(`${what} with nothing turning: ${said}`, !look.turning);
    if (!animated) {
      expect(`${what}: the mark still, nothing in it animated: ${said}`, look.moving === 0 && look.wave.every((one) => one === null));
      return;
    }
    // A calm wave through the mark (card 974): each stroke a sine of 1.6 s, by transform and opacity alone, each a third
    // of a turn behind the one before.
    expect(`${what}: a wave through each of the mark's strokes, 1.6 s a turn, by transform and opacity alone: ${JSON.stringify(look.wave)}`, look.wave.length >= 2 && look.wave.every((one) => one && one.duration === 800 && one.direction === 'alternate' && one.iterations === Infinity && one.state === 'running' && one.changes.sort().join() === 'opacity,transform'));
    const apart = look.wave.slice(1).map((one, at) => (((one.at - look.wave[at].at) % 1600) + 1600) % 1600);
    expect(`${what}: each stroke a third of a turn behind the one before, got ${JSON.stringify(apart)}`, apart.every((gap) => Math.abs(gap - 533) <= 20 || Math.abs(gap - 1067) <= 20));
  };
  /** Reads frames until `holds` is true of the newest, by the frames the page notes itself. */
  const until = (page, holds, what, arg = null) =>
    page.waitForFunction(holds, arg, { timeout: 30000, polling: 'raf' }).catch(() => {
      throw new Error(`expected ${what}`);
    });

  // ── A start as it comes: seen, if at all, only after 400 ms, and gone once the first view is drawn ──
  const quick = await opened();
  await quick.goto(pageAt);
  await quick.getByLabel('Email').waitFor();
  await until(quick, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn');
  const quickFrames = await framesOf(quick);
  const seenEarly = quickFrames.filter((one) => one.start !== null && one.start > 0.001 && one.t < 400);
  expect(`nothing of the screen seen before 400 ms: ${JSON.stringify(seenEarly)}`, seenEarly.length === 0);
  // By its own animation too, whatever frames were drawn: it shows nothing before 400 ms of the page's time.
  const quickCame = await quick.evaluate(() => window.came ?? null);
  expect(`the start's screen showing nothing before 400 ms of the page's time, by its own animation: ${JSON.stringify(quickCame)}`, quickCame && quickCame.delay >= 400 && quickCame.began + quickCame.delay >= 400);

  // ── A start held: the screen comes, quiet; let go, it fades out and the sign-in is there ──
  holding = true;
  // Drawn four times as finely, for the pictures of the wave.
  const page = await opened({ deviceScaleFactor: 4 });
  await page.goto(pageAt);
  await until(page, () => Number(getComputedStyle(document.getElementById('booting')).opacity) === 1, 'the screen come while the start is held');
  const startLook = await lookOf(page, '#booting');
  quiet(startLook, '', "the start's screen");
  /** Where each of the mark's strokes is drawn now. */
  const strokes = () => page.evaluate(() => [...document.querySelectorAll('#booting svg > path')].map((path) => Math.round(path.getBoundingClientRect().top * 100) / 100));
  const stillFirst = await strokes();
  // Half a second of frames drawn: a wave would have carried each stroke a third of a turn by then.
  const framesThen = await page.evaluate(() => performance.now() + 533);
  await until(page, (then) => window.screens.at(-1).t >= then, 'half a second of frames drawn', framesThen);
  const stillThen = await strokes();
  expect(`the mark's strokes where they were a moment later: ${JSON.stringify([stillFirst, stillThen])}`, stillFirst.join() === stillThen.join());
  const come = (await framesOf(page)).filter((one) => one.start !== null);
  const firstSeen = come.find((one) => one.start > 0.001);
  expect(`the screen coming only after 400 ms, got ${JSON.stringify(firstSeen)}`, firstSeen && firstSeen.t >= 400);
  const rising = come.filter((one) => one.start > 0.001).map((one) => one.start);
  // Frame by frame where frames were drawn while it came (on a busy machine there may be none: the fade is then read
  // from its own animation alone), and by its own animation whatever was drawn.
  expect(`the screen fading in, never fainter frame by frame: ${JSON.stringify(rising)}`, rising.every((one, at) => at === 0 || one >= rising[at - 1] - 0.001));
  const startIn = await fadeInOf(page, '#booting');
  fadesIn(startIn, "the start's screen", rising.filter((one) => one < 0.999).length);
  expect(`the start's screen coming only after 400 ms of the page's time, by its own animation: ${JSON.stringify(startIn)}`, startIn.delay >= 400 && startIn.began + startIn.delay >= 400);
  await page.screenshot({ path: `${out}/booting-1-start-${scheme}.png` });
  // The animation kept ready, asked for as it would go in (`booting.ts`): the start's screen saying `data-animate`.
  await page.evaluate(() => document.getElementById('booting').setAttribute('data-animate', ''));
  quiet(await lookOf(page, '#booting'), '', "the start's screen with its animation asked for", true);
  // Three moments of the wave, a third of a turn apart, the mark close: each stroke where the wave has it then. The
  // moments are the wave's own: its strokes held at each time of its timeline in turn. Taken by the clock, a picture
  // that took a second on a busy machine put the first and the third a whole turn apart, the strokes where they were
  // (card 986). Let go, the wave is asked for afresh, so that the style sheet alone says again when it stops: an
  // animation held from a script no longer heeds it.
  const mark = await page.locator('#booting svg').boundingBox();
  const clip = { x: mark.x - 18, y: mark.y - 18, width: mark.width + 36, height: mark.height + 36 };
  const held = (at) =>
    page.evaluate((at) => {
      const screen = document.getElementById('booting');
      if (at === null) {
        screen.removeAttribute('data-animate');
        for (const path of screen.querySelectorAll('svg > path')) void getComputedStyle(path).animationName;
        screen.setAttribute('data-animate', '');
        return;
      }
      for (const one of [...screen.querySelectorAll('svg > path')].flatMap((path) => path.getAnimations()).filter((each) => each.animationName === 'booting-wave')) {
        one.pause();
        one.currentTime = at;
      }
    }, at);
  const placed = [];
  for (const nth of [1, 2, 3]) {
    await held(3200 + (nth - 1) * 533);
    placed.push(await strokes());
    await page.screenshot({ path: `${out}/booting-wave-${nth}-${scheme}.png`, clip, scale: 'device' });
  }
  await held(null);
  expect(`the strokes moving with the wave across three moments, got ${JSON.stringify(placed)}`, new Set(placed.map((one) => one.join())).size === 3);
  const heldAt = (await framesOf(page)).length;
  const startGoes = await fadesSeen(page, 'start');
  letGo();
  await page.getByLabel('Email').waitFor();
  await until(page, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn');
  const goingFrames = (await framesOf(page)).slice(heldAt);
  const going = goingFrames.filter((one) => one.start !== null).map((one) => one.start);
  expect(`the screen fading out, never brighter frame by frame: ${JSON.stringify(going)}`, going.every((one, at) => at === 0 || one <= going[at - 1] + 0.001));
  // The frames drawn while it went, where there were any: nothing under it moving, the mark's wave stopped.
  const between = goingFrames.filter((one) => one.start !== null && one.start > 0.001 && one.start < 0.999);
  expect(`nothing of the page moving under the screen as it fades: ${JSON.stringify(between.map((one) => one.others))}`, between.every((one) => one.others === 0));
  expect(`the mark's wave stopped as the screen fades: ${JSON.stringify(between.map((one) => one.waving))}`, between.every((one) => !one.waving));
  // A slight fade of about 300 ms, easing out, by its own animation.
  const startOut = await goneFade(page, 'start', startGoes);
  fadesOut(startOut, "the start's screen", 300, between.length, true);

  // ── Signed in, the daemon started again under the page ─────────────────
  await page.getByLabel('Email').fill('ada@example.com');
  await page.getByLabel('Password').fill('correct horse');
  await page.getByRole('button', { name: 'Sign in', exact: true }).last().click();
  await page.locator('.rail').waitFor();
  await page.waitForFunction(() => document.querySelector('.booting-again') === null);
  const before = (await framesOf(page)).length;
  const was = daemon;
  daemon = { one: was.one, at: null };
  for (const socket of streams) socket.destroy();
  await stopped(was.one);
  await until(page, () => Number(getComputedStyle(document.querySelector('.booting-again') ?? document.body).opacity) === 1 && document.querySelector('.booting-again') !== null, 'the screen over the page while the daemon is away');
  const awayLook = await lookOf(page, '.booting-again');
  quiet(awayLook, 'Waiting for the daemon', 'the screen over the page');
  await page.screenshot({ path: `${out}/booting-2-away-${scheme}.png` });
  const awayFrames = (await framesOf(page)).slice(before).filter((one) => one.again !== null).map((one) => one.again);
  expect(`the screen over the page fading in, never fainter frame by frame: ${JSON.stringify(awayFrames)}`, awayFrames.every((one, at) => at === 0 || one >= awayFrames[at - 1] - 0.001));
  fadesIn(await fadeInOf(page, '.booting-again'), 'the screen over the page', awayFrames.filter((one) => one > 0.001 && one < 0.999).length);
  const backAt = (await framesOf(page)).length;
  const againGoes = await fadesSeen(page, 'again');
  daemon = await started();
  await until(page, () => document.querySelector('.booting-again') === null, 'the screen gone once the events arrive again');
  const back = (await framesOf(page)).slice(backAt).filter((one) => one.again !== null).map((one) => one.again);
  expect(`the screen over the page fading out, never brighter frame by frame: ${JSON.stringify(back)}`, back.every((one, at) => at === 0 || one <= back[at - 1] + 0.001));
  fadesOut(await goneFade(page, 'again', againGoes), 'the screen over the page', 300, back.filter((one) => one > 0.001 && one < 0.999).length);
  // Signed in as it was, and answering a press.
  await page.locator('.rail').getByRole('button', { name: 'Resources', exact: true }).click();
  await page.getByRole('navigation', { name: 'Resources' }).waitFor();
  await page.screenshot({ path: `${out}/booting-3-back-${scheme}.png` });

  // ── Less movement asked for: a shorter fade, never a cut ───────────────
  holding = true;
  const still = await opened({ reducedMotion: 'reduce' });
  await still.goto(pageAt);
  await until(still, () => Number(getComputedStyle(document.getElementById('booting')).opacity) === 1, 'the screen there while the start is held, with less movement');
  // Asked for, the animation is still never drawn for whoever asks for less movement.
  await still.evaluate(() => document.getElementById('booting').setAttribute('data-animate', ''));
  // Its keyframes alone: a change of the screen's attribute may set the page's own transitions going, which move nothing.
  const stillWave = await still.evaluate(() => [...document.querySelectorAll('#booting svg > path')].flatMap((path) => path.getAnimations()).filter((one) => one.animationName).length);
  expect(`no wave through the mark with less movement, got ${stillWave} animations`, stillWave === 0);
  const stillAt = (await framesOf(still)).length;
  const stillGoes = await fadesSeen(still, 'start');
  letGo();
  await still.getByLabel('Email').waitFor();
  await until(still, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn, with less movement');
  // A shorter fade than the start's, of about 120 ms, and still a fade: by its own animation.
  const stillOut = await goneFade(still, 'start', stillGoes);
  fadesOut(stillOut, "the start's screen with less movement", 120, (await framesOf(still)).slice(stillAt).filter((one) => one.start !== null && one.start > 0.001 && one.start < 0.999).length);
  expect(`the fade with less movement shorter than the start's (${startOut.duration} ms), got ${stillOut.duration} ms`, stillOut.duration < startOut.duration && stillOut.duration >= 100);

  // ── A press as the screen goes lands on the page under it (card 1322) ──
  holding = true;
  const pressed = await opened();
  await pressed.goto(pageAt);
  await until(pressed, () => Number(getComputedStyle(document.getElementById('booting')).opacity) === 1, 'the screen come while the start is held, to be pressed through');
  // Where a press lands, as the page hears it before anything under it does.
  await pressed.evaluate(() => {
    document.addEventListener('pointerdown', (event) => {
      const screen = document.getElementById('booting');
      window.pressedAt = { going: Boolean(screen?.classList.contains('booting-going')), onScreen: Boolean(screen?.contains(event.target)), on: event.target.tagName };
    }, { capture: true, once: true });
  });
  letGo();
  // Held where it is as it goes, so that the press is made while it is going however busy the machine is: its fade
  // paused, and let go once the press is read.
  await until(pressed, () => {
    const screen = document.getElementById('booting');
    if (!screen?.classList.contains('booting-going')) return false;
    for (const one of screen.getAnimations()) one.pause();
    return true;
  }, 'the screen going once the sign-in is drawn');
  // The password's field, which the sign-in does not give the keyboard by itself as it does the email's.
  const field = await pressed.getByLabel('Password').boundingBox();
  const passes = await pressed.evaluate(() => getComputedStyle(document.getElementById('booting')).pointerEvents);
  expect(`the screen taking no press as it goes, got pointer-events ${passes}`, passes === 'none');
  await pressed.mouse.click(field.x + field.width / 2, field.y + field.height / 2);
  const landed = await pressed.evaluate(() => ({ at: window.pressedAt ?? null, focused: document.activeElement?.getAttribute('type') ?? document.activeElement?.tagName }));
  expect(`a press made as the screen goes landing on the page under it, not the screen: ${JSON.stringify(landed)}`, landed.at?.going === true && landed.at.onScreen === false && landed.at.on === 'INPUT');
  expect(`the field pressed through the going screen holding the keyboard: ${JSON.stringify(landed)}`, landed.focused === 'password');
  await pressed.evaluate(() => document.getElementById('booting')?.getAnimations().forEach((one) => one.play()));
  await until(pressed, () => !document.getElementById('booting'), 'the screen gone once its fade is let go');

  // ── Come part of the way, it goes in that part of its time (card 1322) ──
  holding = true;
  const partly = await opened();
  await partly.goto(pageAt);
  // Its coming held halfway through, by its own animation: as far as a start that ends then has it.
  const halfway = await (
    await partly.waitForFunction(() => {
      const screen = document.getElementById('booting');
      const coming = screen?.getAnimations().find((one) => one.animationName === 'booting-in');
      if (!coming) return false;
      const timing = coming.effect.getComputedTiming();
      coming.pause();
      coming.currentTime = Number(timing.delay) + Number(timing.duration) / 2;
      return true;
    }, null, { timeout: 30000, polling: 'raf' })
  ).jsonValue();
  expect('the screen coming, held halfway', halfway === true);
  const reached = await partly.evaluate(() => Number(getComputedStyle(document.getElementById('booting')).opacity));
  expect(`the screen come part of the way, got ${reached}`, reached > 0.2 && reached < 0.95);
  const partlyGoes = await fadesSeen(partly, 'start');
  letGo();
  await until(partly, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn, from part of the way');
  const partOut = await goneFade(partly, 'start', partlyGoes);
  const expected = 300 * reached;
  expect(`the screen going from where it stood (${reached.toFixed(2)}) in that part of 300 ms, about ${Math.round(expected)} ms: ${JSON.stringify(partOut)}`, partOut && Math.abs(partOut.from - reached) <= 0.02 && Math.abs(partOut.duration - expected) <= expected / 5);
  console.log(`come ${reached.toFixed(2)} of the way, the start's screen went in ${partOut?.duration} ms`);

  if (problems.length) throw new Error(`errors in the page:\n${problems.join('\n')}`);
} catch (err) {
  failed = err;
  for (const [nth, page] of pages.entries()) await page.screenshot({ path: `${out}/booting-failed-${nth}.png` }).catch(() => undefined);
} finally {
  letGo();
  await browser?.close();
  front.close();
  await stopped(daemon.one);
  for (const dir of [data, home]) await rm(dir, { recursive: true, force: true });
}
if (failed) {
  console.error(failed);
  process.exit(1);
}
console.log(`pictures are in ${out}`);
