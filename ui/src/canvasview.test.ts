import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bounds, centredOn, fit, mapped, MAX_ZOOM, MIN_ZOOM, onMap, placeNew, seen, stepped, toBoard, toScreen, zoomAt, zoomTo } from './canvasview.ts';
import { CANVAS_COMMANDS, PLAYER_COMMANDS } from './canvascommands.ts';
import type { Context } from './commands.ts';
import { checkedKeymap, clashes, keysKept, layered, pressOf, resolve } from './commands.ts';
import { CLIENT_KEYS, COMMANDS } from './commandspecs.ts';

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

test('every canvas action is a command of the registry with keys, each keys one command, heard on the canvas', () => {
  const ids = CANVAS_COMMANDS.map((one) => one.id);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(ids.every((id) => id.startsWith('canvas.') || id.startsWith('design.')));
  for (const id of ['canvas.zoom-in', 'canvas.zoom-out', 'canvas.zoom-fit', 'canvas.zoom-selection', 'canvas.add-phone', 'canvas.remove', 'canvas.next-page', 'design.detach', 'design.create-component', 'design.go-to-main', 'design.reset-overrides'])
    assert.ok(ids.includes(id), id);
  // Each is the registry's, in the canvas, with an id the daemon keeps a person's keys for.
  for (const command of CANVAS_COMMANDS) {
    const spec = COMMANDS.find((one) => one.id === command.id);
    assert.equal(spec?.context, 'canvas', command.id);
    assert.ok(command.keys.length > 0, `${command.id} has keys`);
    for (const keys of command.keys) assert.deepEqual(keysKept(keys), { keys }, `${keys} is written as it is kept`);
  }
  assert.ok('keymap' in checkedKeymap([{ context: 'canvas', bindings: Object.fromEntries(CANVAS_COMMANDS.map((one) => [one.keys[0]!, one.id])) }]));
  // Every keys are one command's, in the canvas.
  const said = CANVAS_COMMANDS.flatMap((one) => one.keys);
  assert.equal(new Set(said).size, said.length, said.join(' '));
  assert.deepEqual(clashes(CLIENT_KEYS).filter((one) => one.context === 'canvas'), []);
  // A press on the canvas comes to its command, before what the same keys do anywhere.
  const { bindings } = layered([CLIENT_KEYS]);
  const here = new Set<Context>(['anywhere', 'page', 'canvas']);
  const press = (key: string, code: string, more: Partial<{ shiftKey: boolean; altKey: boolean; ctrlKey: boolean }> = {}) =>
    resolve(bindings, [pressOf({ key, code, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false, ...more })!], here, { mac: false, typing: false }).exact[0]?.command ?? null;
  assert.equal(press('+', 'Equal', { shiftKey: true }), 'canvas.zoom-in');
  assert.equal(press('=', 'Equal'), 'canvas.zoom-in');
  assert.equal(press('_', 'Minus', { shiftKey: true }), 'canvas.zoom-out');
  assert.equal(press('!', 'Digit1', { shiftKey: true }), 'canvas.zoom-fit');
  assert.equal(press('ArrowLeft', 'ArrowLeft'), 'canvas.left');
  assert.equal(press('ArrowLeft', 'ArrowLeft', { shiftKey: true }), 'canvas.left-far');
  assert.equal(press('ArrowRight', 'ArrowRight', { altKey: true }), 'canvas.next-frame');
  assert.equal(press('¡', 'Digit1', { altKey: true }), 'canvas.add-phone', "the canvas's Alt+1 before the side panel's");
  assert.equal(press('a', 'KeyA'), null, 'a letter by itself does nothing');
  assert.equal(press('=', 'Equal', { ctrlKey: true }), null, "the browser's own zoom is left to it");
  assert.equal(press('z', 'KeyZ', { ctrlKey: true }), 'design.undo');
  assert.equal(press('Z', 'KeyZ', { ctrlKey: true, shiftKey: true }), 'design.redo');
  assert.equal(press('Enter', 'Enter', { shiftKey: true }), 'design.select-parent');
  assert.equal(press('ArrowDown', 'ArrowDown', { altKey: true }), 'design.next-sibling');
  assert.equal(press('b', 'KeyB', { ctrlKey: true, altKey: true }), 'design.detach');
  assert.equal(press('k', 'KeyK', { ctrlKey: true, altKey: true }), 'design.create-component');
});

test("every player's action is a command of the registry with keys, heard in the player and not the canvas's there", () => {
  const ids = PLAYER_COMMANDS.map((one) => one.id);
  assert.equal(new Set(ids).size, ids.length);
  assert.ok(ids.every((id) => id.startsWith('player.')));
  for (const id of ['player.restart', 'player.back', 'player.phone', 'player.tablet', 'player.desktop', 'player.close']) assert.ok(ids.includes(id), id);
  for (const command of PLAYER_COMMANDS) {
    assert.equal(COMMANDS.find((one) => one.id === command.id)?.context, 'player', command.id);
    assert.ok(command.keys.length > 0, `${command.id} has keys`);
  }
  for (const id of ['canvas.toggle-prototype', 'canvas.play', 'canvas.add-flow', 'design.add-interaction']) assert.ok(CANVAS_COMMANDS.some((one) => one.id === id), id);
  assert.ok('keymap' in checkedKeymap([{ context: 'player', bindings: Object.fromEntries(PLAYER_COMMANDS.map((one) => [one.keys[0]!, one.id])) }]));
  assert.deepEqual(clashes(CLIENT_KEYS).filter((one) => one.context === 'player'), []);
  const { bindings } = layered([CLIENT_KEYS]);
  const press = (here: Context[], key: string, code: string, more: Partial<{ shiftKey: boolean; altKey: boolean; ctrlKey: boolean }> = {}) =>
    resolve(bindings, [pressOf({ key, code, shiftKey: false, altKey: false, ctrlKey: false, metaKey: false, ...more })!], new Set<Context>(here), { mac: false, typing: false }).exact[0]?.command ?? null;
  const playing: Context[] = ['anywhere', 'page', 'player'];
  assert.equal(press(playing, 'Backspace', 'Backspace'), 'player.back', 'Backspace goes back, and takes nothing away');
  assert.equal(press(playing, '¡', 'Digit1', { altKey: true }), 'player.phone');
  assert.equal(press(playing, 'r', 'KeyR', { altKey: true }), 'player.restart');
  assert.equal(press(playing, 'Delete', 'Delete'), null, "the canvas's Delete is not heard while a flow is played");
  assert.equal(press(['anywhere', 'page', 'canvas'], 'Enter', 'Enter', { ctrlKey: true, altKey: true }), 'canvas.play');
  assert.equal(press(['anywhere', 'page', 'canvas'], 'p', 'KeyP', { altKey: true }), 'canvas.toggle-prototype');
});
