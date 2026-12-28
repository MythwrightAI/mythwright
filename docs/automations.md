# Automations

An automation does something by itself when a row of a table is added,
changes, or comes to match what you say: tell you in your inbox when a
build took more than twenty minutes, send somebody an inbox notice when a
row is ticked Public, say something in a channel, set a field of the row, or ask
an agent to do something.

## Make one

Open the table, press the gear at the end of its head (its **Settings**),
and choose **Automations**. **New automation** opens three steps:

1. **When**: a row *comes to match* (the usual), a row *is added*, or a
   row *is added or changed*. Comes to match is once for each row, as it
   starts to meet the conditions: not again while it goes on meeting them,
   and again if it stops and later meets them anew. Rows that were there
   before the automation was made are not acted on.
2. **If**: conditions, exactly as a view's filter has them (Seconds is
   greater than 1200; Result is any of failed). None is every row.
3. **Then**: one or more things, done in order:
   - **Send an inbox message** to you, other people, or an agent from
     outside the factory;
   - **Send an inbox notice**: to people, a notice in their inbox, which
     opens the row (`ring`, as the step is kept);
   - **Say it in a channel**, as the factory's bot;
   - **Set a property** of the row (not of a table a blueprint keeps);
   - **Ask an agent**: a turn of the agent, which its program is paid for
     as any turn is; its reply is said in the project's channel.

   What is said may name the row's properties by their headings, in
   braces: `{Title} took {Seconds} seconds`. The buttons under the words
   put one in where the cursor is. A message opens the row it is about.

Under the steps, a sentence says what it will do as you build it.
**Try it on a row** shows, for the newest row or one you choose, whether it
matches and what would be said, and sends nothing. **Save**, and it is on.

The panel lists each automation as its sentence, with a switch, **Edit**,
**Duplicate** and **Delete** (into the Trash), and when it last acted and
on what. What is wrong with one (whoever wrote it may no longer do what it
does, a field it names is gone) is said there in red, and it does nothing
until it is put right.

## What it may do

Everything an automation does is done by the factory's bot, never as
whoever wrote the row that set it off. It does only what everybody who
wrote it (its table, when, if and then) may do themselves, asked as it is
saved and again each time it acts. Nobody is told of a row they may not
read: of a page, only those who open its place are told, and the others are
passed over. An agent of a project its writer does not open is nobody to it,
as a name nobody has is: such an automation or button is refused, and does
nothing if it was saved before. A table kept private, or kept outside the factory's database
(files, a library's documents, a store service), has no automations.

Each acting is done once, wherever the daemon is stopped: nobody is told
twice. An automation acts at most 60 times an hour unless you say
otherwise (`At most … times an hour`); past that it is held back, and its
line says so. One that sets a field never sets itself off, and a chain of
automations setting one another off stops at three, and says so.

A row that sets nothing off costs a table with automations one look at
them as the row is written; a table with none, nothing.

## From the command line, the API and agents

`mw automation` does what the Automations part of a table's panel does:

```sh
mw automation list shop builds
mw automation try shop builds --if '[{"field": "seconds", "is": "gt", "value": 1200}]' --then '[...]'
mw automation add shop builds --if '[...]' --then '[...]' --title "Slow builds"
mw automation off shop-automations-1
```

`if` and `then` are said as JSON (`mw help automations` shows how). They
are rows of the project's `automations` too, which every door to rows
reads. `GET /api/projects/<project>/automations` lists them with what each
came to, and `POST` there makes one, checked as the client checks it
([api/routes.md](api/routes.md), *Automations*). The first automation made
in a project applies `std/automations`, which declares the table and does
them; that takes `projects:write`.

## How a table's rows get here

The same panel says, first, how the table's rows come to be: the
blueprint that declares it (pressed, its page), what it hears and when
each last came and from whom (*said by something outside the factory*, for
what a script says with a key), how its last run went, or that people
write its rows. A board's panel says, after its automations, the rules of
its columns and the pipelines a column sets off.

The factory's bot, read about on the Members page or beside a channel,
lists the automations it does on tables you may read; each opens its
table's panel.

## A button on each row

What an automation does by itself can be pressed for one row instead. A
column of kind **Button** (Add a property, the `+` after the last
column) holds nothing: each row has the button, held at the table's
right edge so that it is in reach however wide the table is. Pressed, it
**opens** something (the file a column says, such as a build's log; the
row or page a relation names; a web address made from the row; or the
row itself), in the drawer, in this tab or in a new tab; or it **does**
one of the things above (set a property, tell or ring somebody, say it
in a channel, ask an agent) for that row, now, as you and with what you
may do. Whoever may change the table's columns adds one, to a table its
blueprint keeps too, and changes what it does from its column's menu
(*What a press does*).

A log opened in the drawer is read as it is written: at its end, found
in, wrapped or not, copied, and followed while the build still writes;
one gone from the disk says so. It is read only from the folders the
factory's owner allowed (System, *Files of this machine*, or `mw
folders add <folder>`); anywhere else the drawer says that and how, and
reads nothing.

