import assert from 'node:assert/strict';
import { test } from 'node:test';
import { keyed, placeSaid, SCROLL_PX, SCROLL_QUIET_MS, STILL, stepped, swiped, SWIPE_PX, viewedAs, wheeled } from './carousel.ts';
import type { Scrolled } from './carousel.ts';

test('a picture is drawn, an SVG too, a video or a sound played, and anything else shown as a file is peeked at', () => {
  const cases: [string, string, string][] = [
    ['shot.png', 'image/png', 'picture'],
    ['shot.jpg', 'image/jpeg; charset=binary', 'picture'],
    ['chart.svg', 'image/svg+xml', 'picture'],
    ['clip.mp4', 'video/mp4', 'video'],
    ['film.webm', 'video/webm', 'video'],
    ['film.ogv', 'video/ogg', 'video'],
    ['chime.wav', 'audio/wav', 'sound'],
    ['talk.mp3', 'audio/mpeg', 'sound'],
    ['till.log', 'text/plain', 'text'],
    ['till.log', 'application/octet-stream', 'text'],
    ['rows.csv', 'text/csv', 'table'],
    ['report.pdf', 'application/pdf', 'pdf'],
    ['page.html', 'text/html', 'text'],
    ['till.bin', 'application/octet-stream', 'none'],
    ['clip.mov', 'video/quicktime', 'none'],
  ];
  for (const [name, media, as] of cases) assert.equal(viewedAs({ name, media }), as, `${name} ${media}`);
});

test('a step goes round from the last to the first and back, and one of one stays', () => {
  assert.equal(stepped(0, 1, 3), 1);
  assert.equal(stepped(2, 1, 3), 0);
  assert.equal(stepped(0, -1, 3), 2);
  assert.equal(stepped(0, 1, 1), 0);
  assert.equal(stepped(0, -1, 1), 0);
  assert.equal(stepped(0, 1, 0), 0);
  assert.equal(placeSaid(1, 5), '2 of 5');
});

test('the arrows, Page Up and Down, Home and End step, and nothing with a modifier held or with one alone', () => {
  const cases: [string, Record<string, boolean>, number, number, number | null][] = [
    ['ArrowRight', {}, 0, 3, 1],
    ['ArrowRight', {}, 2, 3, 0],
    ['ArrowLeft', {}, 0, 3, 2],
    ['PageDown', {}, 1, 3, 2],
    ['PageUp', {}, 1, 3, 0],
    ['Home', {}, 2, 3, 0],
    ['End', {}, 0, 3, 2],
    ['ArrowRight', { ctrlKey: true }, 0, 3, null],
    ['ArrowRight', { altKey: true }, 0, 3, null],
    ['ArrowRight', { metaKey: true }, 0, 3, null],
    ['ArrowRight', {}, 0, 1, null],
    ['Escape', {}, 0, 3, null],
    ['a', {}, 0, 3, null],
  ];
  for (const [key, held, at, count, to] of cases) assert.equal(keyed({ key, ...held }, at, count), to, `${key} ${JSON.stringify(held)} at ${at} of ${count}`);
});

test('a finger moved left far enough shows the next, right the one before, and down or too little nothing', () => {
  assert.equal(swiped(-SWIPE_PX, 0), 1);
  assert.equal(swiped(SWIPE_PX + 10, 5), -1);
  assert.equal(swiped(-(SWIPE_PX - 1), 0), 0);
  assert.equal(swiped(-60, 50), 0);
  assert.equal(swiped(-120, 70), 1);
  assert.equal(swiped(0, 200), 0);
});

test('a trackpad scrolled sideways steps once a gesture, however long it glides, and again after it was still', () => {
  const heard = (scrolls: [number, number, number][]) => {
    let now: Scrolled = STILL;
    const steps: number[] = [];
    for (const [dx, dy, at] of scrolls) {
      const was = wheeled(now, dx, dy, at);
      now = was.now;
      if (was.step) steps.push(was.step);
    }
    return steps;
  };
  // Building up past the threshold steps once, and the glide after it does not step again.
  assert.deepEqual(heard([[20, 0, 0], [30, 0, 16], [40, 0, 32], [80, 0, 48], [60, 0, 64], [10, 0, 80]]), [1]);
  // Left is back.
  assert.deepEqual(heard([[-SCROLL_PX, 0, 0]]), [-1]);
  // Still for longer than the quiet between, a gesture of its own steps again.
  assert.deepEqual(heard([[SCROLL_PX, 0, 0], [SCROLL_PX, 0, 10], [SCROLL_PX, 0, 10 + SCROLL_QUIET_MS + 1]]), [1, 1]);
  // Scrolling down is no step, and too little across none either.
  assert.deepEqual(heard([[30, 200, 0], [30, 300, 16], [10, 0, 32]]), []);
});
