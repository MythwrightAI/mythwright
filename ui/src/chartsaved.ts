// A chart taken out of the page (card 990, from its bar, `views/chartbar.tsx`):
// the points it draws within its range as CSV, to paste into a spreadsheet,
// and the chart as it is drawn as a drawing (SVG) or a picture (PNG), each
// saved as a file the browser downloads. Nothing is sent anywhere.
//
// A drawing taken out of the page loses the page's style sheet: each
// element of it is given what the page drew it with (`SHOWN`), the colours
// of the theme as they are, so the file looks as the chart did, light or
// dark. Writing the CSV is a plain function with cases (`chartsaved.test.ts`).

import type { Plotted, Series } from './charts.ts';

/** A cell of CSV: quoted where it holds a comma, a quote, a line's end or a space at an end. */
export function csvCell(text: string): string {
  return /[",\r\n]/.test(text) || /^\s|\s$/.test(text) ? `"${text.replace(/"/g, '""')}"` : text;
}

/** Rows as CSV, each line ended as spreadsheets read best. */
export const csvOf = (rows: string[][]): string => rows.map((row) => row.map(csvCell).join(',')).join('\r\n') + '\r\n';

/** What a series is called in a column's head: of a chart coloured by a column, the column drawn and the value. */
const headOf = (one: Pick<Series, 'name' | 'of'>) => (one.of && one.of !== one.name ? `${one.of} (${one.name})` : one.name);

/**
 * The points a chart draws in its range, as CSV: a line for each place along the x axis where any series has one, in
 * their order along it, with what the place is (and the row's name, where each place is a row) and each series' value
 * there as its cell said it, empty where it has none in range. `places` is each series' places in range, by its name.
 */
export function pointsCsv(plot: Pick<Plotted, 'axis' | 'labels' | 'names' | 'rows' | 'xs'>, series: Pick<Series, 'name' | 'of' | 'texts'>[], places: Map<string, number[]>): string {
  const named = !!plot.rows && plot.names.some((name, at) => name !== plot.labels[at]);
  const sets = series.map((one) => new Set(places.get(one.name) ?? []));
  const order = (at: number) => (plot.xs ? (plot.xs[at] ?? at) : at);
  const ats = [...new Set(sets.flatMap((one) => [...one]))].sort((a, b) => order(a) - order(b) || a - b);
  const head = [...(named ? ['Name'] : []), plot.axis || 'X', ...series.map(headOf)];
  const lines = ats.map((at) => [...(named ? [plot.names[at] ?? ''] : []), plot.labels[at] ?? '', ...series.map((one, nth) => (sets[nth]!.has(at) ? (one.texts[at] ?? '') : ''))]);
  return csvOf([head, ...lines]);
}

/** A name for a file of a chart: its words, with nothing a file's name may not hold. */
export function fileNamed(title: string, ending: string): string {
  const plain = title.replace(/[\\/:*?"<>|\u0000-\u001f]+/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 80);
  return `${plain || 'Chart'}.${ending}`;
}

/** What the page draws a chart's elements with, given to each in the drawing taken out of it. */
const SHOWN = ['fill', 'fill-opacity', 'stroke', 'stroke-width', 'stroke-opacity', 'stroke-dasharray', 'stroke-linecap', 'stroke-linejoin', 'opacity', 'font-family', 'font-size', 'font-weight', 'font-variant-numeric', 'visibility'];

const SVG = 'http://www.w3.org/2000/svg';

/** A copy of a drawn SVG with what the page drew each of its elements with written on it. */
function styledCopy(drawn: SVGSVGElement): SVGSVGElement {
  const copy = drawn.cloneNode(true) as SVGSVGElement;
  const from = [drawn, ...drawn.querySelectorAll('*')];
  const to = [copy, ...copy.querySelectorAll('*')];
  from.forEach((element, nth) => {
    const style = getComputedStyle(element);
    const said = SHOWN.map((name) => `${name}:${style.getPropertyValue(name)}`).join(';');
    to[nth]!.setAttribute('style', said);
    to[nth]!.removeAttribute('class');
  });
  return copy;
}

/**
 * A chart as one drawing (SVG): each of its panels' drawings, titles and the legend where they are on the page, on the
 * page's own colour, in `root` (the chart's box).
 */
export function chartSvg(root: HTMLElement): { svg: string; width: number; height: number } {
  const box = root.getBoundingClientRect();
  const parts = [...root.querySelectorAll<SVGSVGElement>('.chart-legend svg, .chart-plot > svg')];
  const words = [...root.querySelectorAll<HTMLElement>('.chart-panel-title, .chart-legend-head, .chart-legend li')];
  const all = [...parts, ...words].map((one) => one.getBoundingClientRect());
  const top = Math.min(...all.map((one) => one.top)) - 8;
  const bottom = Math.max(...all.map((one) => one.bottom)) + 8;
  const [width, height] = [Math.ceil(box.width), Math.ceil(bottom - top)];
  const out = document.createElementNS(SVG, 'svg');
  out.setAttribute('xmlns', SVG);
  out.setAttribute('width', String(width));
  out.setAttribute('height', String(height));
  out.setAttribute('viewBox', `0 0 ${width} ${height}`);
  const ground = document.createElementNS(SVG, 'rect');
  ground.setAttribute('width', '100%');
  ground.setAttribute('height', '100%');
  ground.setAttribute('fill', groundOf(root));
  out.append(ground);
  for (const drawn of parts) {
    const at = drawn.getBoundingClientRect();
    const copy = styledCopy(drawn);
    copy.setAttribute('x', String(at.left - box.left));
    copy.setAttribute('y', String(at.top - top));
    copy.setAttribute('overflow', 'visible');
    out.append(copy);
  }
  for (const one of words) {
    // The words beside a legend's key, or a title: written where the first of their letters is.
    const node = [...one.childNodes].find((child) => child.nodeType === Node.TEXT_NODE && child.textContent?.trim()) ?? [...one.querySelectorAll('*')].flatMap((child) => [...child.childNodes]).find((child) => child.nodeType === Node.TEXT_NODE && child.textContent?.trim());
    if (!node) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    const at = range.getBoundingClientRect();
    const style = getComputedStyle(node.parentElement!);
    const text = document.createElementNS(SVG, 'text');
    text.setAttribute('x', String(at.left - box.left));
    text.setAttribute('y', String(at.bottom - top - (at.height - parseFloat(style.fontSize)) / 2 - 2));
    text.setAttribute('style', `fill:${style.color};font-family:${style.fontFamily};font-size:${style.fontSize};font-weight:${style.fontWeight}`);
    text.textContent = node.textContent!.trim();
    out.append(text);
  }
  return { svg: new XMLSerializer().serializeToString(out), width, height };
}

/** The colour a chart is drawn on: the first box round it with one of its own. */
function groundOf(element: Element | null): string {
  for (let at = element; at; at = at.parentElement) {
    const colour = getComputedStyle(at).backgroundColor;
    if (colour && colour !== 'transparent' && !/rgba\(.*,\s*0\)$/.test(colour)) return colour;
  }
  return '#ffffff';
}

/** Has the browser save `blob` as a file named `name`. */
export function saved(blob: Blob, name: string): void {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(blob);
  link.download = name;
  link.style.display = 'none';
  document.body.append(link);
  link.click();
  link.remove();
  // Let go once the browser has had the file: the next task is after it took it.
  setTimeout(() => URL.revokeObjectURL(link.href), 0);
}

/** A drawing as a picture (PNG), twice as fine as the screen draws it where the screen is fine, for a sharp copy. */
export async function pictureOf(svg: string, width: number, height: number): Promise<Blob> {
  const scale = Math.max(2, window.devicePixelRatio || 1);
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
  try {
    const image = new Image();
    await new Promise<void>((done, failed) => {
      image.onload = () => done();
      image.onerror = () => failed(new Error('The chart could not be drawn as a picture.'));
      image.src = url;
    });
    const canvas = document.createElement('canvas');
    canvas.width = Math.ceil(width * scale);
    canvas.height = Math.ceil(height * scale);
    const drawing = canvas.getContext('2d');
    if (!drawing) throw new Error('This browser draws no pictures.');
    drawing.scale(scale, scale);
    drawing.drawImage(image, 0, 0, width, height);
    return await new Promise<Blob>((done, failed) => canvas.toBlob((blob) => (blob ? done(blob) : failed(new Error('The chart could not be made a picture.'))), 'image/png'));
  } finally {
    URL.revokeObjectURL(url);
  }
}
