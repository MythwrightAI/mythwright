//! What the command line says of the services outside that are known by
//! what they sign: callers, which say that something happened, and issuers,
//! which the factory's owner names, by key, to say who somebody is
//! (decision 0038).

/// Help for these topics, or `None` if it is neither.
pub fn topic(name: &str) -> Option<String> {
    let cli = brand::CLI;
    Some(match name {
        "caller" | "callers" => format!(
            "{cli} caller list
{cli} caller set <name> --topic T --secret S --header H [--project P|--no-project]
       [--prefix P] [--encoding hex|base64] [--signed '{{time}}.{{body}}'] [--time-header H]
       [--time-prefix P] [--within 5m] [--key text|base64|hex]
{cli} caller set <name> --project P|--no-project
{cli} caller remove <name>

A service outside that tells you when something has happened (a payment taken,
a build finished) calls an address, and signs what it sends with a secret the
two of you share. A caller is that service, described once. What it sends to
`/in/<name>` is said as the one topic named when the signature is one its
secret makes, and is refused when it is not. No key is in the address, so
reading the address lets nobody in. Describing one is the owner's.

The secret is set as any other is, and is named here, never given:

  {cli} secret set pay-signing < signing-secret.txt
  {cli} caller set payments --topic shop.paid --secret pay-signing --header X-Signature --prefix sha256= --project shop

`--project` says whose it is: what it sends is told to whoever opens that
project, and heard by the pipelines and blueprints they set up. The event says
so as `event.data.project`, whatever the service writes. A `project` of the
service's own is kept as `event.data.sent.project`.

Without a project, only whoever opens every project hears it, unless what it
sends names one here. `list` says so of each such caller, with the command that
gives it one. `caller set <name> --project P` with nothing else changes the
project alone. Described again with no word of a project, a caller keeps the
one it has, and `--no-project` takes it away.

While its project is in the Trash, or once it is deleted, a call is still taken
and only whoever opens every project hears it. A project given back has its
callers again. One made later under the same id does not have them.

Services differ only in where they put things, which their own pages say:

  the body, in hex after a word          --header X-Signature --prefix sha256=
  the body, in base64                    --header X-Hmac --encoding base64
  a time and the body, in one header     --header Pay-Signature --prefix v1= --time-prefix t=
  written `t=<time>,v1=<signature>`      --signed '{{time}}.{{body}}'
  an id, a time and the body, with the   --header Msg-Signature --prefix v1, --encoding base64 --key base64
  id and time in headers of their own    --time-header Msg-Timestamp --signed '{{header:msg-id}}.{{time}}.{{body}}'

`--signed` is what the service signed: `{{body}}` is what it sent, `{{time}}` when
it says it signed, `{{header:<name>}}` a header. `--key` is how the secret is
written, for a service whose secret is a key in base64. The signature is
HMAC-SHA256. A header that holds several signatures, as one does while a
service changes its secret, is taken when any of them is right.

A call that says when it was signed is refused once it is older than `--within`
(five minutes unless said, a day at most), and one that was taken is said no
second time while it could still be sent again, the daemon started again or not:
it is answered as it was. Each caller has a secret of its own. A service that
signs no time can have a call sent again by anyone who saw it pass, so what a
blueprint does on such a call should be safe to do twice.

The event says who said it: `event.source.actor` is `caller:<name>`."
        ),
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
and elevation, since it lets people in. `list` says the issuers and this factory's id for them,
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
