import assert from 'node:assert/strict';
import { beforeEach, test } from 'node:test';
import { hold, paced, runsLong } from './held.ts';

beforeEach(() => {
  paced.preview = false;
});

/**
 * An edge held where frames come only when the test says, each taking as long as the test says, with every width
 * that was drawn, and every width shown as a preview with the one laid out then; `live` holds an edge that has no
 * preview at all.
 */
function held(towards: 1 | -1 = -1, live = false) {
  const drawn: number[] = [];
  const shown: [number, number][] = [];
  let unshown = 0;
  let waiting = new Map<number, (at: number) => void>();
  let asked = 0;
  let clock = 0;
  const holding = hold({
    width: 300,
    x: 1000,
    towards,
    fit: (wanted) => Math.min(Math.max(wanted, 240), 600),
    draw: (width) => drawn.push(width),
    ...(live ? {} : { show: (width: number, laid: number) => void shown.push([width, laid]), unshow: () => void (unshown += 1) }),
    frame: (work: (at: number) => void) => {
      asked += 1;
      waiting.set(asked, work);
      return asked;
    },
    unframe: (which) => {
      waiting.delete(which);
    },
  });
  /** The next frame, `took` after the one before. */
  const frame = (took = 16) => {
    clock += took;
    const due = [...waiting.values()];
    waiting = new Map();
    for (const work of due) work(clock);
  };
  return { holding, drawn, shown, unshown: () => unshown, frame, asked: () => asked };
}

test('however often the pointer moves, the width is drawn once a frame, and the last place wins', () => {
  const edge = held();
  for (const x of [990, 960, 940, 900]) edge.holding.move(x);
  assert.deepEqual(edge.drawn, [], 'nothing is drawn between frames');
  assert.equal(edge.asked(), 1, 'one frame is asked for, however many moves');
  edge.frame();
  assert.deepEqual(edge.drawn, [400]);
  edge.holding.move(880);
  edge.holding.move(850);
  edge.frame();
  assert.deepEqual(edge.drawn, [400, 450]);
});

test('an edge at the left is made wider by going left, and one at the right by going right', () => {
  const left = held(-1);
  left.holding.move(950);
  left.frame();
  assert.deepEqual(left.drawn, [350]);
  const right = held(1);
  right.holding.move(950);
  right.frame();
  assert.deepEqual(right.drawn, [250]);
});

test('the least and the most it may be hold all the way', () => {
  const edge = held();
  edge.holding.move(2000);
  edge.frame();
  edge.holding.move(0);
  edge.frame();
  assert.deepEqual(edge.drawn, [240, 600]);
});

test('let go, it is as wide as it was last asked to be, drawn at once and said once', () => {
  const edge = held();
  edge.holding.move(900);
  edge.frame();
  edge.holding.move(870);
  // No frame has come since the last move: letting go draws it.
  assert.equal(edge.holding.letGo(), 430);
  assert.deepEqual(edge.drawn, [400, 430]);
  edge.frame();
  assert.deepEqual(edge.drawn, [400, 430], 'the frame that was asked for is taken back');
});

test('let go without having moved, nothing is drawn', () => {
  const edge = held();
  assert.equal(edge.holding.letGo(), 300);
  assert.deepEqual(edge.drawn, []);
});

test('called off, it is as wide as when it was taken hold of', () => {
  const edge = held();
  edge.holding.move(900);
  edge.frame();
  edge.holding.move(800);
  assert.equal(edge.holding.callOff(), 300);
  assert.deepEqual(edge.drawn, [400, 300]);
});

test('a frame with nothing new draws nothing', () => {
  const edge = held();
  edge.holding.move(900);
  edge.frame();
  edge.holding.move(900);
  edge.frame();
  assert.deepEqual(edge.drawn, [400]);
});

test('frames run long when four in a row took over 60 ms, or one over 150, the first of a drag not counted', () => {
  for (const [frames, long] of [
    [[], false],
    [[400], false],
    [[400, 16, 17, 16], false],
    [[16, 33, 33, 16, 33, 33, 16, 50, 16], false],
    [[50, 50, 33, 17, 17, 50, 50, 50, 50, 50, 50, 50], false],
    [[16, 67, 67, 67, 16, 67, 67, 67, 16], false],
    [[16, 61, 61, 61, 61], true],
    [[83, 83, 83, 83], false],
    [[83, 83, 83, 83, 83], true],
    [[16, 16, 140], false],
    [[16, 16, 151], true],
    [[16, 60, 60, 60, 60, 60], false],
  ] as const) {
    assert.equal(runsLong(frames), long, `${frames.join(' ')}`);
  }
});

/** Moves the edge 10 to the left and lets a frame taking `took` come, `times` times. */
function dragged(edge: ReturnType<typeof held>, times: number, took: number, from = 1000) {
  for (let nth = 1; nth <= times; nth += 1) {
    edge.holding.move(from - nth * 10);
    edge.frame(took);
  }
}

test('where the frames keep up, the whole drag is laid out, and nothing is ever a preview', () => {
  const edge = held();
  dragged(edge, 20, 16);
  assert.equal(edge.drawn.length, 20);
  assert.deepEqual(edge.shown, []);
  assert.equal(paced.preview, false);
  assert.equal(edge.holding.letGo(), 500);
  assert.equal(edge.unshown(), 0);
});

test('once frames run long, the rest of the drag is a preview from the width laid out, laid out once as it is let go', () => {
  const edge = held();
  dragged(edge, 6, 83);
  // The first frame and the four after it ran long; what is drawn at the fifth frame is the last laid out.
  assert.deepEqual(edge.drawn, [310, 320, 330, 340, 350]);
  assert.deepEqual(edge.shown, [[360, 350]]);
  assert.equal(paced.preview, true);
  dragged(edge, 3, 16, 940);
  assert.deepEqual(edge.drawn, [310, 320, 330, 340, 350], 'nothing laid out while it is a preview');
  assert.deepEqual(edge.shown, [[360, 350], [370, 350], [380, 350], [390, 350]]);
  edge.holding.move(905);
  assert.equal(edge.holding.letGo(), 395);
  assert.deepEqual(edge.drawn, [310, 320, 330, 340, 350, 395], 'laid out once, at the width it was let go at');
  assert.equal(edge.unshown(), 1);
});

test('called off while a preview, the preview goes and it is laid out as when it was taken hold of', () => {
  paced.preview = true;
  const edge = held();
  dragged(edge, 3, 16);
  assert.deepEqual(edge.drawn, []);
  assert.equal(edge.holding.callOff(), 300);
  assert.deepEqual(edge.drawn, [], 'the layout never left it');
  assert.equal(edge.unshown(), 1);
});

test('a page that ran long once has every drag after it a preview from the first frame', () => {
  const first = held();
  dragged(first, 3, 200);
  first.holding.letGo();
  const next = held();
  dragged(next, 2, 16);
  assert.deepEqual(next.drawn, []);
  assert.deepEqual(next.shown, [[310, 300], [320, 300]]);
});

test('an edge with no preview is drawn live however long its frames take', () => {
  const edge = held(-1, true);
  dragged(edge, 5, 80);
  assert.deepEqual(edge.drawn, [310, 320, 330, 340, 350]);
  assert.equal(paced.preview, false);
});
