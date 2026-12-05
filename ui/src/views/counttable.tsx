// What a table's rows come to counted by one column (`charts.ts` `counted`),
// read as a table: each value, how many rows say it, the sums of its other
// numbers, and its share of every row with a bar as long as the share. A
// list's values (a card's labels) are each counted, a row in each it holds,
// so that its shares come to more than the whole. The chart it is switched
// with is the same counts drawn (`chartview.tsx`, card 946).

import type { Column } from '../charts.ts';
import { titled } from '../table.ts';
import { many } from '../util.ts';

export function CountTable({ columns, what }: { columns: Column[]; what: string }) {
  const [by, ...rest] = columns;
  if (!by || by.texts.length === 0) return <p class="faint chart-none">There are no {what === 'table' ? 'rows' : many(what)} to count.</p>;
  const share = rest.find((one) => one.share);
  const numbers = rest.filter((one) => !one.share);
  const named = (name: string) => (name === 'Rows' && what !== 'table' ? titled(many(what)) : name);
  return (
    <div class="count-table-frame">
      <table class="count-table">
        <thead>
          <tr>
            <th scope="col">{by.name}</th>
            {numbers.map((one) => (
              <th key={one.name} scope="col" class="count-number">
                {named(one.name)}
              </th>
            ))}
            {share && <th scope="col">{share.name}</th>}
          </tr>
        </thead>
        <tbody>
          {by.texts.map((label, row) => (
            <tr key={`${label}\u0001${row}`}>
              <th scope="row">{label}</th>
              {numbers.map((one) => (
                <td key={one.name} class="count-number">
                  {one.texts[row]}
                </td>
              ))}
              {share && (
                <td class="count-share">
                  <span class="count-bar" aria-hidden="true">
                    <span style={{ width: `${Math.min(100, Math.max(0, share.values[row] ?? 0))}%` }} />
                  </span>
                  <span class="count-number">{share.texts[row]}</span>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
