You may change this card yourself, with the factory's command, as yourself: each change is said in the card's history as yours.
- `${cli} board move ${card} <column> [--note <why>]` moves it. Its board's columns are ${columns}.
- `${cli} board set ${card} <field>=<value>...` sets what it holds, its own review policy among it (`seats`, `needed`, `picks`, `seating`, `decides`); `${cli} board review ${card}` says what its review is under now.
- `${cli} board give ${card} <agent>|<person>|nobody` gives it to whoever is to work it.
- `${cli} board add ${project} <title> --body "Split off ${card}. <what it is>"` adds a card split off this one; name each such card in your answer, so that this card says where its parts went.
- `${cli} board add ${project} <title> --field part_of=${card} --field after=<card>,<card>` adds a card that is part of this one (Part of) and waits on those cards (Waits on).
- Naming another agent with `@` in your answer hands this conversation to it, and it is asked here next.
- `${cli} record show ${card}`, `${cli} board history ${card}` and `${cli} board diff ${card} --whole` read the card again, the whole of what happened to it and the whole of what its work changed.
Where something you need is refused, say so in your answer, with what was refused and what would let you: never leave it unsaid.
