// The quiet screen as the client starts, and while the daemon is started again under an open page (card 869,
// `src/booting.ts`, `src/views/restarting.tsx`), read frame by frame by what the page draws, never by a wait for a time.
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
// (three moments of it in `booting-wave-*.png`), stopped as it fades. Let go, it fades out frame by frame and the
// sign-in is there. Signed in, the daemon is stopped and started again on the same data:
// the same screen over the page, saying it waits for the daemon, and once the events arrive again it fades out, the
// page signed in as it was and answering a press. The start's screen goes as a slight, calm fade (card 938): about 300 ms,
// easing out, read by its opacity frame by frame, nothing of the page under it moving meanwhile. Where less movement is
// asked for, it goes by a shorter fade of about 120 ms, never a cut. The environment variables are those of
// walkthrough.mjs.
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
      const frame = () => {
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
        words: screen.textContent.trim(),
        // Anything going round and round, and anything at all of the mark's strokes: still unless an animation is asked for.
        turning: screen.getAnimations({ subtree: true }).some((one) => one.effect.getComputedTiming().iterations === Infinity && one.animationName !== 'booting-wave'),
        moving: screen.getAnimations({ subtree: true }).filter((one) => one.effect?.target !== screen).length,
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
  expect(`the screen fading in, never fainter frame by frame: ${JSON.stringify(rising)}`, rising.every((one, at) => at === 0 || one >= rising[at - 1] - 0.001) && rising.some((one) => one > 0.001 && one < 0.999));
  await page.screenshot({ path: `${out}/booting-1-start-${scheme}.png` });
  // The animation kept ready, asked for as it would go in (`booting.ts`): the start's screen saying `data-animate`.
  await page.evaluate(() => document.getElementById('booting').setAttribute('data-animate', ''));
  quiet(await lookOf(page, '#booting'), '', "the start's screen with its animation asked for", true);
  // Three moments of the wave, a third of a turn apart, the mark close: each stroke where the wave has it then.
  const mark = await page.locator('#booting svg').boundingBox();
  const clip = { x: mark.x - 18, y: mark.y - 18, width: mark.width + 36, height: mark.height + 36 };
  const placed = [];
  for (const nth of [1, 2, 3]) {
    placed.push(await strokes());
    await page.screenshot({ path: `${out}/booting-wave-${nth}-${scheme}.png`, clip, scale: 'device' });
    await page.waitForTimeout(533);
  }
  expect(`the strokes moving with the wave across three moments, got ${JSON.stringify(placed)}`, new Set(placed.map((one) => one.join())).size === 3);
  const heldAt = (await framesOf(page)).length;
  letGo();
  await page.getByLabel('Email').waitFor();
  await until(page, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn');
  const goingFrames = (await framesOf(page)).slice(heldAt);
  const going = goingFrames.filter((one) => one.start !== null).map((one) => one.start);
  expect(`the screen fading out, never brighter frame by frame: ${JSON.stringify(going)}`, going.every((one, at) => at === 0 || one <= going[at - 1] + 0.001) && going.some((one) => one > 0.001 && one < 0.999));
  /** A fade as its frames read it: when it began (the last frame whole) and ended (the first frame gone), and its frames between. */
  const fadeOf = (frames, which) => {
    const whole = frames.findLastIndex((one) => one[which] !== null && one[which] >= 0.999);
    const gone = frames.findIndex((one, at) => at > whole && (one[which] === null || one[which] <= 0.001));
    return { began: frames[whole]?.t, ended: frames[gone]?.t, between: frames.slice(whole + 1, gone) };
  };
  const fade = fadeOf(goingFrames, 'start');
  const took = fade.ended - fade.began;
  // A slight fade of about 300 ms: never quicker than its time, and on a busy machine a frame or two slower.
  expect(`the start's screen fading out over about 300 ms, got ${took} ms: ${JSON.stringify(fade)}`, took >= 280 && took <= 900);
  // Easing out: most of it goes early, so the first half of its time is on the whole fainter than a straight line's.
  const firstHalf = fade.between.filter((one) => one.t - fade.began <= took / 2).map((one) => one.start);
  const mean = firstHalf.reduce((sum, one) => sum + one, 0) / Math.max(1, firstHalf.length);
  expect(`the fade easing out, its first half fainter than a straight line's, got ${JSON.stringify(firstHalf)}`, firstHalf.length > 0 && mean < 0.72);
  expect(`nothing of the page moving under the screen as it fades: ${JSON.stringify(fade.between.map((one) => one.others))}`, fade.between.every((one) => one.others === 0));
  expect(`the mark's wave stopped as the screen fades: ${JSON.stringify(fade.between.map((one) => one.waving))}`, fade.between.every((one) => !one.waving));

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
  const backAt = (await framesOf(page)).length;
  daemon = await started();
  await until(page, () => document.querySelector('.booting-again') === null, 'the screen gone once the events arrive again');
  const back = (await framesOf(page)).slice(backAt).filter((one) => one.again !== null).map((one) => one.again);
  expect(`the screen over the page fading out, never brighter frame by frame: ${JSON.stringify(back)}`, back.every((one, at) => at === 0 || one <= back[at - 1] + 0.001) && back.some((one) => one > 0.001 && one < 0.999));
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
  letGo();
  await still.getByLabel('Email').waitFor();
  await until(still, () => !document.getElementById('booting'), 'the screen gone once the sign-in is drawn, with less movement');
  const stillFade = fadeOf((await framesOf(still)).slice(stillAt), 'start');
  const stillTook = stillFade.ended - stillFade.began;
  expect(`a short fade of the screen with less movement, not a cut, got ${stillTook} ms: ${JSON.stringify(stillFade)}`, stillFade.between.some((one) => one.start > 0.001 && one.start < 0.999) && stillTook >= 100 && stillTook < took && stillTook <= 600);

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
