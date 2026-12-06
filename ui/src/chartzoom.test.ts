import assert from 'node:assert/strict';
import { test } from 'node:test';
import { barAt, boundsOf, draggedAlong, endOf, endSaid, heldRange, heldScale, keptNumber, LEAST, LEAST_SHARE, NEAR, nearestAlong, nearestPoint, overPlot, pannedBy, panPixels, placesAlong, placesAround, placesPanned, SLACK, valueAt, wheelFactor, wheelIs, wheelPixels, zoomedAround } from './chartzoom.ts';

test('a point says its row only where the pointer is within NEAR of its middle, the nearest where two are', () => {
  const spots = [
    { at: 0, x: 100, y: 100 },
    { at: 1, x: 120, y: 100 },
  ];
  const cases: [number, number, number | null][] = [
    [100, 100, 0],
    [100 - NEAR, 100, 0],
    [100 - NEAR - 1, 100, null],
    [100, 100 + NEAR + 1, null],
    [108, 100, 0],
    [112, 100, 1],
    [300, 300, null],
    [60, 100, null],
  ];
  for (const [x, y, at] of cases) assert.equal(nearestPoint(spots, x, y), at, `${x},${y}`);
  assert.equal(nearestPoint([], 0, 0), null, 'a panel with no points says nothing');
});

test("a bar says its place where the pointer is on it or just past its edges, and a short bar is LEAST tall round its end", () => {
  const bars = [
    { at: 0, left: 10, right: 30, top: 50, bottom: 200 },
    { at: 1, left: 40, right: 60, top: 199, bottom: 200 },
  ];
  const cases: [number, number, number | null][] = [
    [20, 100, 0],
    [10 - SLACK, 100, 0],
    [10 - SLACK - 1, 100, null],
    [20, 50 - SLACK, 0],
    [20, 50 - SLACK - 1, null],
    [20, 30, null],
    [50, 199.5 - LEAST / 2, 1],
    [50, 150, null],
    [35, 120, null],
  ];
  for (const [x, y, at] of cases) assert.equal(barAt(bars, x, y), at, `${x},${y}`);
});

test('along a line the crosshair snaps to the nearest place along the x axis, and only over the plot', () => {
  const spots = [
    { at: 0, x: 50 },
    { at: 1, x: 150 },
    { at: 2, x: 250 },
  ];
  assert.equal(nearestAlong(spots, 90), 0);
  assert.equal(nearestAlong(spots, 110), 1);
  assert.equal(nearestAlong(spots, 999), 2);
  assert.equal(nearestAlong([], 10), null);
  const plot = { left: 40, top: 10, width: 300, height: 200 };
  assert.equal(overPlot(plot, 100, 100), true);
  assert.equal(overPlot(plot, 20, 100), false, 'over the y axis words');
  assert.equal(overPlot(plot, 100, 230), false, 'over the x axis words');
  assert.equal(overPlot(plot, 36, 100, 4), true, 'within slack');
});

test('a held scale starts and ends where it is held, names its ends, and rules the round values between that do not crowd them', () => {
  const cases: [number, number, number[]][] = [
    [75, 150, [75, 100, 120, 140, 150]],
    [0, 1000, [0, 500, 1000]],
    [0.5, 0.9, [0.5, 0.6, 0.7, 0.8, 0.9]],
    [-10, 10, [-10, -5, 0, 5, 10]],
  ];
  for (const [lo, hi, ticks] of cases) {
    const scale = heldScale(lo, hi);
    assert.deepEqual([scale.min, scale.max], [lo, hi], `${lo} to ${hi}`);
    assert.deepEqual(scale.ticks, ticks, `${lo} to ${hi}`);
  }
  const logged = heldScale(5, 5000, { log: true });
  assert.deepEqual([logged.min, logged.max, logged.log], [5, 5000, true]);
  assert.deepEqual(logged.ticks, [5, 10, 100, 1000, 5000]);
  assert.deepEqual(heldScale(9, 1100, { log: true }).ticks, [9, 100, 1100], 'a power of ten crowding an end is not ruled');
  assert.deepEqual(heldScale(75, 150, { clear: 0.2 }).ticks, [75, 100, 120, 150], 'kept further from its ends where the axis is short');
  assert.deepEqual([heldScale(150, 75).min, heldScale(150, 75).max], [75, 150], 'held the wrong way round, in order');
});

test('a value is found at a share of a scale, linear or by powers of ten', () => {
  assert.equal(valueAt({ min: 0, max: 200, log: false }, 0.25), 50);
  assert.ok(Math.abs(valueAt({ min: 1, max: 1000, log: true }, 2 / 3) - 100) < 1e-9);
});

test('an axis held at one end runs to where its rows reach at the other', () => {
  const reach = { lo: 3, hi: 900 };
  assert.equal(heldRange(undefined, reach), null);
  assert.equal(heldRange({ lo: null, hi: null }, reach), null);
  assert.deepEqual(heldRange({ lo: 75, hi: 150 }, reach), { lo: 75, hi: 150 });
  assert.deepEqual(heldRange({ lo: 75, hi: null }, reach), { lo: 75, hi: 900 });
  assert.deepEqual(heldRange({ lo: null, hi: 150 }, reach), { lo: 3, hi: 150 });
  assert.deepEqual(heldRange({ lo: 1000, hi: null }, reach), { lo: 1000, hi: 2000 }, 'held from past where the rows reach');
  assert.equal(heldRange({ lo: 75, hi: null }, null), null, 'nothing to reach');
});

test("an x axis's ends as a view keeps them are read as the times its rows are placed at, and written back", () => {
  assert.equal(endOf(12.5), 12.5);
  assert.equal(endOf('2026-11-22'), Date.UTC(2026, 10, 22));
  assert.equal(endOf('2026-11-22T09:30'), Date.UTC(2026, 10, 22, 9, 30));
  assert.equal(endOf('2026-11-22 18:00'), Date.UTC(2026, 10, 22, 18));
  assert.equal(endOf('soon'), null);
  assert.equal(endOf(null), null);
  assert.equal(endSaid(Date.UTC(2026, 10, 22)), '2026-11-22');
  assert.equal(endSaid(Date.UTC(2026, 10, 22, 9, 30)), '2026-11-22T09:30');
  for (const said of ['2026-11-22', '2026-11-22T09:30']) assert.equal(endSaid(endOf(said)!), said);
});

test('a dragged box zooms an axis only where it was dragged far enough along it', () => {
  const at = (share: number) => share * 1000;
  assert.equal(draggedAlong(100, 104, 400, at), null, 'a press, not a drag');
  assert.deepEqual(draggedAlong(300, 100, 400, at), { lo: 250, hi: 750 }, 'dragged either way');
  assert.deepEqual(draggedAlong(-50, 200, 400, at), { lo: 0, hi: 500 }, 'held to the plot');
  assert.deepEqual(placesAlong(10, 130, 50, 0, 10), { lo: 0, hi: 2 });
  assert.deepEqual(placesAlong(10, 130, 50, 4, 10), { lo: 4, hi: 6 }, 'from the first place drawn');
  assert.equal(placesAlong(10, 40, 50, 0, 10), null, 'one place is no range');
});

test('a number kept from a dragged box has no float dust', () => {
  assert.equal(keptNumber(75.00000000001), 75);
  assert.equal(keptNumber(149.98765), 150);
  assert.equal(keptNumber(1234.5678), 1235);
  assert.equal(keptNumber(0.012345678), 0.01235);
  assert.equal(keptNumber(123456.7), 123500);
  assert.equal(keptNumber(0), 0);
});

const near = (got: { lo: number; hi: number } | null, lo: number, hi: number, what: string) => {
  assert.ok(got && Math.abs(got.lo - lo) < 1e-6 && Math.abs(got.hi - hi) < 1e-6, `${what}: got ${JSON.stringify(got)}, wanted ${lo} to ${hi}`);
};

test('a wheel over a chart zooms with Ctrl or ⌘ (a pinch too), pans with Shift or sideways, and is otherwise the page’s', () => {
  const wheel = (over: Partial<{ ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; deltaX: number; deltaY: number }>) => wheelIs({ ctrlKey: false, metaKey: false, shiftKey: false, deltaX: 0, deltaY: 0, ...over });
  assert.equal(wheel({ deltaY: 100 }), 'scroll', 'a plain wheel scrolls the page');
  assert.equal(wheel({ deltaY: -3, ctrlKey: true }), 'zoom', 'a pinch is Ctrl and the wheel');
  assert.equal(wheel({ deltaY: 100, metaKey: true }), 'zoom');
  assert.equal(wheel({ deltaY: 100, shiftKey: true }), 'pan');
  assert.equal(wheel({ deltaX: 40, deltaY: 5 }), 'pan', 'a swipe sideways');
  assert.equal(wheel({ deltaX: 5, deltaY: 40 }), 'scroll', 'a swipe mostly down');
  assert.equal(panPixels({ shiftKey: true, deltaX: 0, deltaY: 100 }), 100, 'Shift turns down into across');
  assert.equal(panPixels({ shiftKey: true, deltaX: 100, deltaY: 0 }), 100, 'where the browser turned it already');
  assert.equal(panPixels({ shiftKey: false, deltaX: -30, deltaY: 2 }), -30);
  assert.equal(wheelPixels(3, 1), 48, 'lines');
  assert.equal(wheelPixels(1, 2, 700), 700, 'pages');
  assert.equal(wheelPixels(-120, 0), -120);
  assert.ok(wheelFactor(-100) < 1 && wheelFactor(100) > 1, 'up is in, down is out');
  assert.ok(Math.abs(wheelFactor(-100) * wheelFactor(100) - 1) < 1e-12, 'in and out again is where it was');
});

test('zoomed round the pointer, the value under it stays where it is, and out as far as the rows reach is no zoom', () => {
  const all = { lo: 0, hi: 1000 };
  near(zoomedAround(all, all, 0.5, 0.5), 250, 750, 'in by half round the middle');
  near(zoomedAround(all, all, 0.25, 0.5), 125, 625, 'round a quarter of the way along: 250 stays a quarter along');
  near(zoomedAround(all, all, 0, 0.5), 0, 500, 'round the start');
  near(zoomedAround({ lo: 100, hi: 200 }, all, 0.5, 2), 50, 250, 'out round the middle');
  near(zoomedAround({ lo: 0, hi: 100 }, all, 0.5, 2), 0, 200, 'out, held within what the rows reach');
  assert.equal(zoomedAround({ lo: 100, hi: 900 }, all, 0.5, 2), null, 'out past all of it is no zoom');
  assert.equal(zoomedAround(all, all, 0.5, 1.2), null, 'out from no zoom is still none');
  const least = zoomedAround({ lo: 500, hi: 500.2 }, all, 0.5, 0.01)!;
  assert.ok(Math.abs(least.hi - least.lo - 1000 * LEAST_SHARE) < 1e-9, 'never narrower than the least share');
  const logged = zoomedAround({ lo: 1, hi: 10000 }, { lo: 1, hi: 10000 }, 0.5, 0.5, true)!;
  near(logged, 10, 1000, 'on a log scale by powers of ten');
  near(zoomedAround({ lo: 0, hi: 10 }, { lo: 0, hi: 100 }, 0.5, 0.5, true), 2.5, 7.5, 'a log scale reaching nothing zooms as a straight one');
});

test('a zoomed range pans by its values within what the rows reach, and one not zoomed does not pan', () => {
  const all = { lo: 0, hi: 1000 };
  near(pannedBy({ lo: 100, hi: 200 }, all, 50), 150, 250, 'on');
  near(pannedBy({ lo: 100, hi: 200 }, all, -500), 0, 100, 'held at the start');
  near(pannedBy({ lo: 800, hi: 900 }, all, 500), 900, 1000, 'held at the end');
  assert.equal(pannedBy(all, all, 50), null);
  near(pannedBy({ lo: 10, hi: 100 }, { lo: 1, hi: 1000 }, 1, true), 100, 1000, 'by a power of ten on a log scale');
  assert.deepEqual(boundsOf({ lo: 3, hi: 900 }, null, { lo: 0, hi: 100 }, undefined, { lo: 50, hi: 1000 }), { lo: 0, hi: 1000 });
});

test('an axis of words is zoomed and panned by whole places, never fewer than two, all of them no zoom', () => {
  const all = { lo: 0, hi: 9 };
  assert.deepEqual(placesAround(all, 10, 0.5, 2), { lo: 1, hi: 8 }, 'in by two round the middle, one from each end');
  assert.deepEqual(placesAround(all, 10, 0, 2), { lo: 0, hi: 7 }, 'at the start, both from the far end');
  assert.deepEqual(placesAround(all, 10, 1, 2), { lo: 2, hi: 9 }, 'at the end, both from the start');
  assert.deepEqual(placesAround({ lo: 3, hi: 4 }, 10, 0.5, 1), { lo: 3, hi: 4 }, 'never fewer than two');
  assert.deepEqual(placesAround({ lo: 3, hi: 5 }, 10, 0.5, -2), { lo: 2, hi: 6 }, 'out by two');
  assert.equal(placesAround({ lo: 1, hi: 8 }, 10, 0.5, -4), null, 'out to all of them');
  assert.equal(placesAround(all, 1, 0.5, 1), null, 'one place is never zoomed');
  assert.deepEqual(placesPanned({ lo: 2, hi: 4 }, 10, 3), { lo: 5, hi: 7 });
  assert.deepEqual(placesPanned({ lo: 2, hi: 4 }, 10, -9), { lo: 0, hi: 2 }, 'held at the start');
  assert.deepEqual(placesPanned({ lo: 2, hi: 4 }, 10, 1.7), { lo: 3, hi: 5 }, 'whole places only');
  assert.equal(placesPanned(all, 10, 2), null, 'all of them do not pan');
});
