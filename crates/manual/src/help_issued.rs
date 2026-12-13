//! What the command line says of issuers: services outside the factory's
//! owner names, by key, to say who somebody is (decision 0038).

/// Help for this topic, or `None` if it is not it.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "issuer" | "issuers" => format!(
            "{cli} issuer list
{cli} issuer add <name> --key <public key> [--key <next key>] --vouch any|@example.com|<address>... [--session 1d]
{cli} issuer remove <name>
{cli} issuer cut <name> <account> [--not]
{cli} issuer keypair --out <file>
{cli} issuer sign --from <file> --for <factory id> --subject <id> --name <name> [--email <address>] [--within 5m]

An issuer is a service outside, such as your organisation's sign-in, that
says who somebody is. You name it here by its Ed25519 public key. It signs a
short statement for somebody, and whoever brings that statement here is
signed in as the account that is theirs. Nothing here ever asks the issuer
anything, so the factory goes on working while it is away.

`add` names one, or says it again: its keys (one, and the next while it
changes keys), whom it may vouch for (`any`, every address at a domain as
`@example.com`, or one address; `--vouch` again for each), and how long a
session it opens lasts (a day unless said, 5m to 30d). It takes `admin`
and elevation, since it lets people in, and the premium or enterprise tier,
as inviting does. `list` says the issuers and this factory's id for them,
which each statement for this factory must name.

A statement is checked by the key it names: it must be one of an issuer's,
its signature that key's, for this factory, not expired, and good once.
The account is found by the issuer and whom it means (its subject), never
by an address. One an address of another account here has is refused. Such
an account signs in by the issuer's word alone, and is refused a password.

Taking access away reaches everything an issuer let in. `remove` ends
every session of the accounts it vouched for and withdraws every key they
made, stopping what those keys applied; the accounts stay. Taking a key
away in `add`, or narrowing whom it may vouch for, does the same for the
accounts that reaches. `cut <name> <account>` does it for one account,
by its id or address, and `--not` lets it back.

What nothing reaches is a statement already made, until it expires. That
is why one lives ten minutes at most: ask the issuer to make them for a
few minutes and to stop making them for anybody it no longer vouches for.

`keypair` and `sign` ask no daemon: they are what an issuer does, for whoever
writes one or tries the door. `keypair` writes a new private key to a file
readable by you alone and prints its public key. `sign` prints a statement
signed with that file's key for the factory `--for` names. A program brings
it to `POST /api/signin/issued` as `{{\"statement\": \"st1....\"}}`. A
browser is sent to the client's own address with `#issued=<statement>` on
the end, which a browser sends nowhere and the page takes off at once.
`docs/api.md` writes the statement out for whoever writes an issuer."
        ),
        _ => return None,
    })
}
