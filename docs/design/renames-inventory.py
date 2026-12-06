#!/usr/bin/env python3
"""The renames design's inventory and check (card 902, round 5), read from commits with `git`, nothing built or run.

    python3 docs/design/renames-inventory.py inventory <commit> <word> [<plural>]
        Every place the word stands at <commit>, in lists:
          items     each Rust item of a crate's sources (`src/`, not its tests, whose names are sentences) named with
                    it: fn, struct, enum, mod, type, trait, const, static, union; each enum variant; each field of a
                    type that does not serialize; each type a macro of the program makes; each file named with it;
          serde     each field, variant or struct variant's field of a type deriving Serialize or Deserialize;
          macro     each invocation of a macro the program defines that says it (compared whole by `check`);
          captured  each string of the shipped Rust that says it inside braces: a format string's captured name,
                    or a route's parameter. A card a keeps the name, as `check` holds it to;
          debugged  each shipped Rust string with a `?` placeholder (Debug output), with its line, to be read;
          strings   each string literal of what ships, Rust or script, holding the word as a word;
          readers   each property the client, its checks and the hand-written API docs read by the word.
        Counts first, then every line.

    python3 docs/design/renames-inventory.py check <base> <head>
        What a card a may not change, compared between two commits, for each part of what ships (a crate, the
        client, the blueprints, a package, an example, the window) on its own:
          - every string literal of its Rust (`src/` and `build.rs`) and scripts, as a multiset, read by a lexer
            (strings across lines, raw and byte strings, character literals, comments of both kinds);
          - every field, variant and struct variant's field of a type deriving Serialize or Deserialize;
          - every invocation of a macro the program defines, token by token;
        and, across the commit, every changed file: only Rust, and a file of `docs/` that no `include_str!` of the
        program names, may change. Not read: an item a `macro_rules!` body declares as `$name` with fields of its
        own, of which the program has none (round 5, opus-1), and `Location::caller()`'s file and line in a
        sentence (`journal::Db::standing`). Prints each difference and exits 1 where there is one.

    python3 docs/design/renames-inventory.py selftest
        The planted cases at d3d0061c9: each change of something that ships, made in memory, must print a
        difference; renaming only the code's own names must print none.
"""

import functools
import re
import subprocess
import sys
from collections import Counter

RUST = re.compile(r"\.rs$")
SCRIPT = re.compile(r"\.(ts|tsx|js|mjs)$")
WHERE = ["crates", "ui/src", "ui/scripts", "behaviours", "extensions", "examples", "xtask", "desktop"]
DOCS = ["docs/api"]
# What the program is: its sources and build scripts, never its tests, its checks or the build's tooling, whose
# strings quote the code they read and move with it. Compiling and the gate hold those.
SHIPPED = re.compile(
    r"^(?:crates/[^/]+/(?:src/|build\.rs$)|ui/src/|behaviours/|extensions/|examples/[^/]+/(?:src|blueprints)/"
    r"|desktop/(?:src/|build\.rs$))")
BASE = "d3d0061c9"


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def tree(commit, roots):
    """Each file under the roots at the commit, by its path: its text."""
    listed = [path for path in git("ls-tree", "-r", "--name-only", commit, "--", *roots).splitlines()]
    asked = "".join(f"{commit}:{path}\n" for path in listed).encode()
    out = subprocess.run(["git", "cat-file", "--batch"], input=asked, capture_output=True, check=True).stdout
    texts, at = {}, 0
    for path in listed:
        header_end = out.index(b"\n", at)
        size = int(out[at:header_end].split()[2])
        texts[path] = out[header_end + 1:header_end + 1 + size].decode("utf-8", "replace")
        at = header_end + 1 + size + 1
    return texts


def part(path):
    """The part of what ships a path is of: a crate, the client, a package, an example, the window."""
    return "/".join(path.split("/")[:2])


# --- Rust, as the compiler reads it -------------------------------------------------------------------------------

IDENT = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
RAW = re.compile(r"(?:b|c)?r(#*)\"")
NUMBER = re.compile(r"[0-9][0-9A-Za-z_]*(?:\.[0-9][0-9A-Za-z_]*)?")


def tokens(text):
    """Rust's tokens, each (kind, value, line): `str` (its text between the quotes, escapes as written), `char`,
    `ident`, `life`, `num`, `punct`. Comments, line and nested block, are dropped."""
    at, end, line = 0, len(text), 1
    while at < end:
        c = text[at]
        if c == "\n":
            line += 1
            at += 1
        elif c.isspace():
            at += 1
        elif text.startswith("//", at):
            stop = text.find("\n", at)
            at = end if stop < 0 else stop
        elif text.startswith("/*", at):
            depth, scan = 1, at + 2
            while scan < end and depth:
                if text.startswith("/*", scan):
                    depth, scan = depth + 1, scan + 2
                elif text.startswith("*/", scan):
                    depth, scan = depth - 1, scan + 2
                else:
                    scan += 1
            line += text.count("\n", at, scan)
            at = scan
        elif (raw := RAW.match(text, at)) is not None:
            closing = '"' + raw.group(1)
            stop = text.find(closing, raw.end())
            stop = end if stop < 0 else stop
            yield "str", text[raw.end():stop], line
            line += text.count("\n", at, stop)
            at = stop + len(closing)
        elif c == '"' or (c in "bc" and text.startswith('"', at + 1)):
            start = at + (1 if c == '"' else 2)
            scan = start
            while scan < end and text[scan] != '"':
                scan += 2 if text[scan] == "\\" else 1
            yield "str", text[start:scan], line
            line += text.count("\n", at, scan)
            at = scan + 1
        elif c == "'" or (c == "b" and text.startswith("'", at + 1)):
            start = at + (1 if c == "'" else 2)
            if text.startswith("\\", start):
                scan = start + 1
                if text.startswith("u{", scan):
                    scan = text.index("}", scan) + 1
                elif text.startswith("x", scan):
                    scan += 3
                else:
                    scan += 1
                yield "char", text[start:scan], line
                at = scan + 1
            elif start + 1 < end and text[start + 1] == "'":
                yield "char", text[start], line
                at = start + 2
            else:
                named = IDENT.match(text, start)
                yield "life", named.group(0) if named else "", line
                at = named.end() if named else start
        elif text.startswith("r#", at) and IDENT.match(text, at + 2):
            named = IDENT.match(text, at + 2)
            yield "ident", named.group(0), line
            at = named.end()
        elif (named := IDENT.match(text, at)) is not None:
            yield "ident", named.group(0), line
            at = named.end()
        elif (number := NUMBER.match(text, at)) is not None:
            yield "num", number.group(0), line
            at = number.end()
        else:
            yield "punct", c, line
            at += 1


OPEN, CLOSE = "([{", ")]}"


def closing(toks, at):
    """The index of the token closing the bracket at `at`."""
    depth = 0
    for scan in range(at, len(toks)):
        if toks[scan][0] == "punct" and toks[scan][1] in OPEN:
            depth += 1
        elif toks[scan][0] == "punct" and toks[scan][1] in CLOSE:
            depth -= 1
            if depth == 0:
                return scan
    return len(toks) - 1


def is_(tok, value):
    return tok[0] in ("punct", "ident") and tok[1] == value


def named_inside(toks, start, stop, depth_of_names):
    """Each (line, name) inside toks[start:stop] standing as a field or a variant at the given brace depth: an
    identifier after `{`, `,`, an attribute's `]` or a visibility, and for fields followed by one `:`."""
    depth, previous = 0, None
    found = []
    at = start
    while at < stop:
        kind, value, line = toks[at]
        if kind == "punct" and value == "#":
            # An attribute: `#[...]`, never a name.
            at = closing(toks, at + 1) + 1
            previous = ("punct", "]", line)
            continue
        if kind == "punct" and value in OPEN:
            depth += 1 if value == "{" else 0
            if value != "{":
                at = closing(toks, at) + 1
                previous = ("punct", ")", line)
                continue
        elif kind == "punct" and value == "}":
            depth -= 1
        elif kind == "ident" and depth == depth_of_names and value not in ("pub", "crate", "in", "super", "self"):
            after = previous is None or (previous[0] == "punct" and previous[1] in "{,]") or is_(previous, "pub") \
                or (previous[0] == "punct" and previous[1] == ")" and at >= 2 and is_(toks[at - 1], ")"))
            if after:
                found.append((line, value, at))
        previous = toks[at]
        at += 1
    return found


def items_of(toks, serde_only=None):
    """Each struct and enum, as (line, kind, name, serializes, fields), fields being (line, name, what it is)."""
    out = []
    at = 0
    while at < len(toks):
        kind, value, line = toks[at]
        if kind == "ident" and value in ("struct", "enum", "union") and at + 1 < len(toks) and toks[at + 1][0] == "ident":
            # The attributes just before it, past a visibility.
            back = at - 1
            if back >= 0 and is_(toks[back], ")"):
                while back >= 0 and not is_(toks[back], "("):
                    back -= 1
                back -= 1
            if back >= 0 and is_(toks[back], "pub"):
                back -= 1
            serializes = False
            while back >= 0 and is_(toks[back], "]"):
                depth, scan = 0, back
                while scan >= 0:
                    if toks[scan][0] == "punct" and toks[scan][1] in CLOSE:
                        depth += 1
                    elif toks[scan][0] == "punct" and toks[scan][1] in OPEN:
                        depth -= 1
                        if depth == 0:
                            break
                    scan -= 1
                said = [tok[1] for tok in toks[scan:back + 1]]
                if said and "derive" in said and ("Serialize" in said or "Deserialize" in said):
                    serializes = True
                back = scan - 2 if scan >= 1 and is_(toks[scan - 1], "#") else scan - 1
                if back >= 0 and is_(toks[back], "!"):
                    back -= 1
            name = toks[at + 1][1]
            scan, angle = at + 2, 0
            while scan < len(toks):
                tok = toks[scan]
                if is_(tok, "<"):
                    angle += 1
                elif is_(tok, ">") and not is_(toks[scan - 1], "-"):
                    angle -= 1
                elif angle <= 0 and tok[0] == "punct" and tok[1] in "{(;":
                    break
                scan += 1
            fields = []
            if scan < len(toks) and is_(toks[scan], "{"):
                stop = closing(toks, scan)
                if value == "enum":
                    for line_of, variant, place in named_inside(toks, scan, stop, 1):
                        fields.append((line_of, variant, "variant"))
                        if place + 1 < stop and is_(toks[place + 1], "{"):
                            inner = closing(toks, place + 1)
                            for line_in, field, spot in named_inside(toks, place + 1, inner, 1):
                                if is_(toks[spot + 1], ":") and not is_(toks[spot + 2], ":"):
                                    fields.append((line_in, field, f"field of {variant}"))
                else:
                    for line_of, field, place in named_inside(toks, scan, stop, 1):
                        if place + 1 < stop and is_(toks[place + 1], ":") and not is_(toks[place + 2], ":"):
                            fields.append((line_of, field, "field"))
            out.append((line, value, name, serializes, fields))
            at += 2
            continue
        at += 1
    return out


def macros_defined(texts):
    """The names of the macros the program defines itself."""
    names = set()
    for path, text in texts.items():
        if RUST.search(path) and SHIPPED.search(path):
            toks = list(tokens(text))
            for at in range(len(toks) - 2):
                if is_(toks[at], "macro_rules") and is_(toks[at + 1], "!") and toks[at + 2][0] == "ident":
                    names.add(toks[at + 2][1])
    return names | {"stringify"}


def invocations(toks, macros):
    """Each (line, name, said) invocation of one of the macros, `said` its tokens whole."""
    for at in range(len(toks) - 2):
        if toks[at][0] == "ident" and toks[at][1] in macros and is_(toks[at + 1], "!") \
                and toks[at + 2][0] == "punct" and toks[at + 2][1] in OPEN and not is_(toks[at - 1], "macro_rules"):
            stop = closing(toks, at + 2)
            yield toks[at][2], toks[at][1], " ".join(f"{tok[0][0]}:{tok[1]}" for tok in toks[at:stop + 1])


# --- Scripts ------------------------------------------------------------------------------------------------------

SCRIPT_STRING = re.compile(r"\"((?:[^\"\\\n]|\\.)*)\"|'((?:[^'\\\n]|\\.)*)'|`((?:[^`\\]|\\.)*)`", re.S)
COMMENT_SCRIPT = re.compile(r"^\s*//.*$", re.M)


def strings(path, text):
    """Each (line, value) string literal of a file."""
    if RUST.search(path):
        for kind, value, line in tokens(text):
            if kind == "str":
                yield line, value
    elif SCRIPT.search(path):
        body = COMMENT_SCRIPT.sub("", text)
        for match in SCRIPT_STRING.finditer(body):
            said = next(group for group in match.groups() if group is not None)
            yield body.count("\n", 0, match.start()) + 1, said


INCLUDE = re.compile(r"include_(?:str|bytes)!\(\s*\"([^\"]+)\"\s*\)")


def included(texts):
    """Each file the shipped Rust brings into the program by a path it spells whole."""
    found = set()
    for path, text in texts.items():
        if RUST.search(path) and SHIPPED.search(path):
            for named in INCLUDE.findall(text):
                parts = path.split("/")[:-1]
                for piece in named.split("/"):
                    if piece == "..":
                        parts.pop()
                    elif piece != ".":
                        parts.append(piece)
                found.add("/".join(parts))
    return found


# --- What a commit ships ------------------------------------------------------------------------------------------

@functools.lru_cache(maxsize=None)
def file_taken(path, text, macros):
    """One file's strings, serialized names and invocations of the program's own macros."""
    whose = part(path)
    said = Counter((whose, value) for _, value in strings(path, text))
    carried, invoked = Counter(), Counter()
    if RUST.search(path):
        toks = list(tokens(text))
        for _, _, name, serializes, fields in items_of(toks):
            if serializes:
                carried.update((whose, field) for _, field, _ in fields)
        invoked.update((whose, said_whole) for _, _, said_whole in invocations(toks, macros))
    return said, carried, invoked


def taken(texts):
    """Per part of what ships: its strings, its serialized names and its own macros' invocations, as multisets."""
    macros = frozenset(macros_defined(texts))
    said, carried, invoked = Counter(), Counter(), Counter()
    for path, text in texts.items():
        if not SHIPPED.search(path) or not (RUST.search(path) or SCRIPT.search(path)):
            continue
        one = file_taken(path, text, macros)
        said.update(one[0])
        carried.update(one[1])
        invoked.update(one[2])
    return said, carried, invoked


def differences(base_texts, head_texts, changed):
    """Each difference a card a may not make, as a line to print."""
    out = []
    for label, old, new in zip(["string", "serialized name", "macro invocation"], taken(base_texts), taken(head_texts)):
        for key in sorted(set(old) | set(new)):
            if old[key] != new[key]:
                whose, value = key
                shown = value if len(value) < 160 else value[:157] + "..."
                out.append(f"{label} in {whose} {shown!r}: {old[key]} before, {new[key]} after")
    brought_in = included(base_texts) | included(head_texts)
    for path in sorted(changed):
        if path.endswith(".rs"):
            continue
        # The docs the program does not ship (this script among them, and the glossary and the ledger a card writes).
        if path.startswith("docs/") and path not in brought_in and not SHIPPED.search(path):
            continue
        out.append(f"changed file {path}: a card a changes only Rust, and what of `docs/` the program does not ship")
    return out


def check(base, head):
    changed = set()
    for line in git("diff", "--name-status", "-M", base, head).splitlines():
        changed.update(line.split("\t")[1:])
    wrong = differences(tree(base, WHERE + ["docs"]), tree(head, WHERE + ["docs"]), changed)
    for line in wrong:
        print(line)
    print(f"{len(wrong)} differences")
    sys.exit(1 if wrong else 0)


# --- The inventory ------------------------------------------------------------------------------------------------

ITEM_KINDS = ("fn", "struct", "enum", "mod", "type", "trait", "const", "static", "union")
DEBUGGED = re.compile(r"\{[\w.]*:[^{}]*\?\}")


def inventory(commit, word, plural):
    words = re.compile(rf"(?i)(?<![a-z]){word}s?(?![a-z])") if not plural else re.compile(
        rf"(?i)(?<![a-z])(?:{word}|{plural})(?![a-z])")
    part_of = re.compile(rf"(?i){word}")
    captured = re.compile(rf"\{{\s*[\w.]*{word}\w*\s*(?::[^{{}}]*)?\}}", re.I)
    lists = {name: [] for name in ["items", "serde", "macro", "captured", "debugged", "strings", "readers"]}
    texts = tree(commit, WHERE + DOCS)
    macros = macros_defined(texts)
    for path, text in texts.items():
        if "/fixtures/" in path:
            continue
        if path.endswith(".md"):
            if path.startswith("docs/api"):
                for number, line in enumerate(text.split("\n"), 1):
                    if re.search(rf"`[^`]*\b{word}s?\b[^`]*`", line, re.I):
                        lists["readers"].append(f"{path}:{number}: {line.strip()[:140]}")
            continue
        shipped = SHIPPED.search(path) is not None
        if RUST.search(path) and "/src/" in path:
            toks = list(tokens(text))
            if part_of.search(path.rsplit("/", 1)[-1]):
                lists["items"].append(f"{path}: (the file's own name)")
            for at in range(len(toks) - 1):
                if toks[at][0] == "ident" and toks[at][1] in ITEM_KINDS and toks[at + 1][0] == "ident" \
                        and part_of.search(toks[at + 1][1]):
                    lists["items"].append(f"{path}:{toks[at + 1][2]}: {toks[at][1]} {toks[at + 1][1]}")
            for line, kind, name, serializes, fields in items_of(toks):
                for line_of, field, said in fields:
                    if part_of.search(field):
                        if serializes:
                            lists["serde"].append(f"{path}:{line_of}: {name}.{field}")
                        else:
                            lists["items"].append(f"{path}:{line_of}: {said} {name}::{field}")
            for line, name, said in invocations(toks, macros):
                if part_of.search(said):
                    lists["macro"].append(f"{path}:{line}: {name}!({said[:120]})")
                made = [tok.split(":", 1)[1] for tok in said.split(" ")[3:] if tok.startswith("i:")]
                made = [found for found in made if found not in ("pub", "enum", "struct", "crate", "derive")]
                if made and name != "stringify" and part_of.search(made[0]):
                    lists["items"].append(f"{path}:{line}: made by {name}! {made[0]}")
        for number, said in strings(path, text):
            if shipped and RUST.search(path):
                if captured.search(said):
                    lists["captured"].append(f"{path}:{number}: {said[:160]!r}")
                if DEBUGGED.search(said):
                    lists["debugged"].append(f"{path}:{number}: {said[:160]!r}")
            if words.search(said):
                lists["strings"].append(f"{path}:{number}: {said[:200]!r}")
        if SCRIPT.search(path) and path.startswith("ui/"):
            for number, line in enumerate(text.split("\n"), 1):
                for read in re.findall(rf"\.(?:{word}s?)\b|\[['\"]{word}s?['\"]\]", line, re.I):
                    lists["readers"].append(f"{path}:{number}: {read}")
    print(f"# {word} at {git('rev-parse', '--short', commit).strip()}")
    for name, found in lists.items():
        tops = Counter(part(entry.split(":", 1)[0]) for entry in found)
        print(f"{name}: {len(found)}  ({', '.join(f'{top} {count}' for top, count in sorted(tops.items()))})")
    for name, found in lists.items():
        print(f"\n## {name}")
        for entry in sorted(found):
            print(entry)


# --- The planted cases --------------------------------------------------------------------------------------------

def planted(texts):
    """Each (what, path, change) planted at d3d0061c9: a change of one thing that ships."""

    def once(path, old, new):
        def change(text):
            assert old in text, f"{path} no longer says {old!r}"
            return text.replace(old, new, 1)
        return path, change

    def every_word(path, old, new):
        def change(text):
            return re.sub(rf"\b{old}\b", new, text)
        return path, change

    return [
        ("an answer key", *once("crates/api/src/routes/work.rs", '"instances"', '"processes"')),
        ("a table made by a string across lines", *once("crates/runs/src/schema.rs", "CREATE TABLE instances",
                                                         "CREATE TABLE processes")),
        ("SQL after a character literal `'\"'`", *once("crates/studio/src/held.rs", "FROM records WHERE",
                                                       "FROM rows WHERE")),
        ("SQL after a character literal, in the journal", *once("crates/journal/src/moved.rs",
                                                                 "DROP TABLE temp.there_before;", "DROP TABLE temp.gone;")),
        ("`mw`'s help across lines", *once("crates/manual/src/help.rs", "Starts an instance of a blueprint",
                                            "Starts a process of a blueprint")),
        ("a raw string", *once("crates/behaviours/src/builders.rs", "a builder of {{PROJECT}}",
                               "a maker of {{PROJECT}}")),
        ("a serialized field", *once("crates/runs/src/store.rs", "pub instance: String", "pub process: String")),
        ("a struct variant's field on the device protocol", *once("crates/gateway/src/wire.rs",
                                                                   "        hub: String,\n        device: String,",
                                                                   "        hub: String,\n        member: String,")),
        ("a variant made by the program's own macro", *once("crates/runs/src/store.rs", "    Starting => \"starting\",",
                                                            "    Begun => \"starting\",")),
        ("a const captured in SQL by name", *every_word("crates/runs/src/", "INSTANCE_COLUMNS", "PROCESS_COLUMNS")),
        ("a local captured in a message by name", *every_word("crates/cli/src/applied.rs", "instance", "process")),
        ("a prompt an agent is asked in", *once("behaviours/std/prompts/card.md", "\n", "\n\n")),
        ("a guide built into the program", *once("docs/first-run.md", "\n", "\n\n")),
        ("the client's reading of a key", *once("ui/src/api.ts", "instance", "process")),
    ]


def own_names(texts):
    """Renaming only the code's own names, as a rename by the compiler would: each word whole, in every Rust file."""
    renamed = {"InstanceInfo": "ProcessInfo", "InstanceFilter": "ProcessFilter", "InstancesQuery": "ProcessesQuery",
               "MOST_INSTANCES": "MOST_PROCESSES", "insert_instance": "insert_process",
               "update_instance_definition": "update_process_definition"}
    pattern = re.compile(r"\b(" + "|".join(renamed) + r")\b")
    return {path: pattern.sub(lambda found: renamed[found.group(1)], text) if RUST.search(path) else text
            for path, text in texts.items()}


def selftest():
    texts = tree(BASE, WHERE + ["docs"])
    failed = 0
    for what, path, change in planted(texts):
        changed = dict(texts)
        paths = [one for one in texts if one.startswith(path) and RUST.search(one)] if path.endswith("/") else [path]
        for one in paths:
            changed[one] = change(texts[one])
        found = differences(texts, changed, {one for one in paths if changed[one] != texts[one]})
        print(f"{'caught' if found else 'MISSED'}: {what} ({path}), {len(found)} differences")
        for line in found[:3]:
            print(f"    {line}")
        failed += 0 if found else 1
    renamed = own_names(texts)
    moved = {path for path in texts if renamed[path] != texts[path]}
    found = differences(texts, renamed, moved)
    print(f"{'held' if not found else 'WRONG'}: the code's own names renamed in {len(moved)} files, "
          f"{len(found)} differences")
    for line in found[:5]:
        print(f"    {line}")
    failed += 1 if found else 0
    print(f"{failed} planted cases wrong")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    if len(sys.argv) >= 4 and sys.argv[1] == "inventory":
        inventory(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
    elif len(sys.argv) == 4 and sys.argv[1] == "check":
        check(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 2 and sys.argv[1] == "selftest":
        selftest()
    else:
        print(__doc__)
        sys.exit(2)
