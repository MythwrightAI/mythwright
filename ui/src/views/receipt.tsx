// Under a message an agent was asked in: who has it, and whether they are
// at it or it waits behind what they are at (`athand.ts`). It is the
// factory saying what it knows of the agent's turns, and never words put
// in the agent's mouth; it goes once the agent's turn for it ends, when
// what the agent said is there instead.

import { computed } from '@preact/signals';
import { receipts, receiptSaid, waiting } from '../athand.ts';
import { showAgent, working } from '../store.ts';
import { clock } from '../util.ts';

// Which turns are at work and what each answers, as one text: what an agent prints as it goes changes `working` and not this,
// so the messages of a channel are not drawn again for every line printed.
const held = computed(() =>
  Object.entries(working.value)
    .map(([slot, work]) => `${slot} ${work.turn ?? ''} ${work.reply_to ?? ''} ${work.started ?? ''}`)
    .join('\n'),
);
const byMessage = computed(() => {
  void held.value;
  return receipts(working.peek(), waiting.value);
});

export function Receipts({ message }: { message: string }) {
  const found = byMessage.value.get(message);
  if (!found) return null;
  return (
    <div class="receipts" role="status">
      {found.map((one) => (
        <button key={one.slot} type="button" class={one.at ? 'ghost link receipt at' : 'ghost link receipt'} title={`Read about ${one.slot}`} onClick={() => showAgent(one.slot)}>
          <span class="receipt-dot" aria-hidden="true" />
          {receiptSaid(one, clock)}
        </button>
      ))}
    </div>
  );
}
