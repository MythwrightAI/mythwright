import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bounds, centredOn, fit, mapped, MAX_ZOOM, MIN_ZOOM, onMap, placeNew, seen, stepped, toBoard, toScreen, zoomAt, zoomTo } from './canvasview.ts';
import { CANVAS_COMMANDS, commandOf } from './canvascommands.ts';

const near = (a: number, b: number) => assert.ok(Math.abs(a - b) < 1e-9, `${a} is not ${b}`);

test('zooming at a point keeps the board point under it where it was, within the zooms there are', () => {
  const view = { x: 120, y: -40, zoom: 0.5 };
  const at = { x: 300, y: 200 };
  const under = toBoard(view, at);
  for (const factor of [2, 0.25, 1.1]) {
    const zoomed = zoomAt(view, factor, at);
    const back = toScreen(zoomed, under);
    near(back.x, at.x);
    near(back.y, at.y);
  }
  assert.equal(zoomTo(view, 100, at).zoom, MAX_ZOOM);
  assert.equal(zoomTo(view, 0, at).zoom, MIN_ZOOM);
});

test('the keys step through the usual zooms, both ways', () => {
  assert.equal(stepped(1, true), 1.25);
  assert.equal(stepped(1, false), 0.75);
  assert.equal(stepped(0.6, true), 0.67);
  assert.equal(stepped(MAX_ZOOM, true), MAX_ZOOM);
});

test('fitting shows every frame in the middle, never closer than asked', () => {
  const frames = [{ x: 0, y: 0, width: 390, height: 844 }, { x: 470, y: 0, width: 1440, height: 900 }];
  const all = bounds(frames)!;
  assert.deepEqual(all, { x: 0, y: 0, width: 1910, height: 900 });
  const view = fit(all, { width: 1000, height: 600 });
  const left = toScreen(view, { x: all.x, y: all.y });
  const right = toScreen(view, { x: all.x + all.width, y: all.y + all.height });
  assert.ok(left.x >= 47.9 && right.x <= 952.1 && left.y >= 47.9 && right.y <= 552.1, JSON.stringify([left, right]));
  near(left.x + right.x, 1000);
  assert.equal(fit({ x: 0, y: 0, width: 10, height: 10 }, { width: 1000, height: 600 }).zoom, 1);
  assert.equal(bounds([]), null);
});

test('a frame added goes after the last on the right, level with the highest', () => {
  assert.deepEqual(placeNew([]), { x: 0, y: 0 });
  assert.deepEqual(placeNew([{ x: 0, y: 40, width: 390, height: 844 }, { x: 500, y: -20, width: 390, height: 844 }]), { x: 970, y: -20 });
});

test('the minimap holds the frames and what is seen, and a point pressed on it is put in the middle', () => {
  const frames = [{ x: 0, y: 0, width: 400, height: 800 }];
  const view = { x: 0, y: 0, zoom: 1 };
  const board = { width: 800, height: 600 };
  const map = mapped(frames, view, board, { width: 200, height: 120 });
  const shown = onMap(map, seen(view, board));
  const frame = onMap(map, frames[0]!);
  for (const rect of [shown, frame]) assert.ok(rect.x >= 5.9 && rect.y >= 5.9 && rect.x + rect.width <= 194.1 && rect.y + rect.height <= 114.1, JSON.stringify(rect));
  const moved = centredOn(view, map, { x: frame.x + frame.width / 2, y: frame.y + frame.height / 2 }, board);
  const middle = toScreen(moved, { x: 200, y: 400 });
  near(middle.x, 400);
  near(middle.y, 300);
});

test('every canvas action is a command with keys, each keys one command', () => {
  const ids = CANVAS_COMMANDS.map((one) => one.id);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(ids.every((id) => id.startsWith('canvas.') || id.startsWith('design.')));
  for (const id of ['canvas.zoomIn', 'canvas.zoomOut', 'canvas.zoomFit', 'canvas.zoomSelection', 'canvas.addPhone', 'canvas.removeFrame', 'canvas.nextPage']) assert.ok(ids.includes(id), id);
  const press = (key: string, code: string, more: Partial<{ shiftKey: boolean; altKey: boolean; ctrlKey: boolean }> = {}) =>
    commandOf({ key, code, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false, ...more });
  assert.deepEqual(press('+', 'Equal', { shiftKey: true }), { id: 'canvas.zoomIn', more: false });
  assert.deepEqual(press('=', 'Equal'), { id: 'canvas.zoomIn', more: false });
  assert.deepEqual(press('!', 'Digit1', { shiftKey: true }), { id: 'canvas.zoomFit', more: false });
  assert.deepEqual(press('ArrowLeft', 'ArrowLeft'), { id: 'canvas.left', more: false });
  assert.deepEqual(press('ArrowLeft', 'ArrowLeft', { shiftKey: true }), { id: 'canvas.left', more: true });
  assert.deepEqual(press('ArrowRight', 'ArrowRight', { altKey: true }), { id: 'canvas.nextFrame', more: false });
  assert.deepEqual(press('¡', 'Digit1', { altKey: true }), { id: 'canvas.addPhone', more: false });
  assert.equal(press('a', 'KeyA'), null, 'a letter by itself does nothing');
  assert.equal(press('=', 'Equal', { ctrlKey: true }), null, "the browser's own zoom is left to it");
  assert.deepEqual(press('z', 'KeyZ', { ctrlKey: true }), { id: 'design.undo', more: false });
  assert.deepEqual(press('Z', 'KeyZ', { ctrlKey: true, shiftKey: true }), { id: 'design.redo', more: false });
  assert.deepEqual(press('Enter', 'Enter', { shiftKey: true }), { id: 'design.selectParent', more: false });
  assert.deepEqual(press('ArrowDown', 'ArrowDown', { altKey: true }), { id: 'design.nextSibling', more: false });
  // Every keys are one command's.
  const said = CANVAS_COMMANDS.flatMap((one) => one.keys.map((keys) => keys.said));
  assert.equal(new Set(said).size, said.length, said.join(' '));
});
