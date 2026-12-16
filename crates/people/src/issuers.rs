//! Issuers: services outside that the factory's owner named, by key, to say
//! who somebody is; and the sign-in a statement of theirs opens.
//!
//! An issuer is a name, the public halves of its Ed25519 keys (one, or two
//! while it changes keys), what it may vouch for (anybody, the addresses of
//! a domain, some addresses), how long a session it opens lasts, and the
//! subjects the owner cut off one by one. Nothing here reaches an issuer:
//! the factory checks a statement by the key it was given once, so it goes
//! on working while the issuer is away (decision 0038).
//!
//! A statement ([`crate::stated`]) is checked in this order, each refusal
//! one sentence: it reads as one; some issuer here holds the key it names;
//! the signature is that key's; it is for this factory; its times are good;
//! the issuer may vouch for whom it names, and that subject was not cut off;
//! its nonce was not used. Then the account that is the issuer's subject's
//! is found or made ([`crate::outside`]) and a session opened, in one write
//! with the nonce kept and the sign-in said.
//!
//! Taking access away reaches everything an issuer's word let in. An account
//! an issuer vouches for has no password (one is refused it,
//! `Identity::set_password`), so every session it has and every key it made
//! came through that issuer: removing the issuer, taking a key from it,
//! narrowing what it may vouch for, or cutting one subject off ends each
//! session of the accounts it reaches and withdraws their keys. What nothing
//! reaches is a statement already made, until it expires: which is why one
//! lives ten minutes at most.

use base64::Engine;
use journal::optional;
use kernel::{Error, Principal, Result, Source};
use rusqlite::params;
use serde::Serialize;
use serde_json::json;

use crate::identity::{Account, Identity, SignedIn, digest, normalise_email};
use crate::keys::Withdrawing;
use crate::stated::{self, Said};

/// The step of the identity's tables that keeps issuers (card 1362): each with its keys, whom it may vouch for and
/// the subjects cut off, as lists of text, and how long a session it opens lasts; and each statement's nonce, kept
/// while the statement could still be taken, so that it signs somebody in once.
pub(crate) const STEP: &str = "
    CREATE TABLE issuers (
        name TEXT PRIMARY KEY,
        keys TEXT NOT NULL,
        vouches TEXT NOT NULL,
        session INTEGER NOT NULL,
        cut TEXT NOT NULL,
        made_by TEXT NOT NULL,
        created INTEGER NOT NULL
    ) WITHOUT ROWID;

    CREATE TABLE issued_nonces (
        issuer TEXT NOT NULL,
        nonce TEXT NOT NULL,
        expires INTEGER NOT NULL,
        PRIMARY KEY (issuer, nonce)
    ) WITHOUT ROWID;
";

/// The most keys one issuer holds: one, and the next while it changes.
pub const MOST_KEYS: usize = 4;

/// The most words of what one issuer may vouch for.
const MOST_VOUCHES: usize = 100;

/// How long a session an issuer's statement opens lasts, unless the owner
/// says: a day, after which the issuer is asked again.
pub const SESSION_MS: i64 = 24 * 3600 * 1000;

/// The longest and shortest a session it opens may be said to last.
const SESSION_MOST_MS: i64 = 30 * 24 * 3600 * 1000;
const SESSION_LEAST_MS: i64 = 5 * 60 * 1000;

/// The domain of the address an account is written with where its issuer
/// gave none: one no address can ever be at (RFC 2606), so that nobody
/// signs in by it and no real address is taken by it.
pub const NO_ADDRESS: &str = "issued.invalid";

/// An issuer, as the owner named it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Issuer {
    pub name: String,
    /// Its public keys, each in base64url.
    pub keys: Vec<String>,
    /// Whom it may vouch for: `any`, `@example.com`, `ada@example.com`.
    pub vouches: Vec<String>,
    /// How long a session it opens lasts, in milliseconds.
    pub session: i64,
    /// The subjects the owner cut off one by one.
    pub cut: Vec<String>,
    /// Who named it, as an actor.
    pub by: String,
    pub created: i64,
    /// Why nothing signed with one of its keys is believed, where one is no
    /// key: one kept by a program from before that was looked at.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

/// Why what is signed with one of `keys` is not believed, if one is nobody's
/// key (card 1564).
fn unbelieved(keys: &[String]) -> Option<String> {
    let why = keys.iter().find_map(|key| stated::key_of(key).err())?;
    Some(format!(
        "what is signed with one of its keys signs nobody in: {}. Name it again with its right keys, which ends \
         the sessions and withdraws the keys of everybody it let in",
        why.message
    ))
}

/// What taking access away came to: the sessions ended, and the keys
/// withdrawn, each with those made with it.
#[derive(Clone, Debug, Default)]
pub struct Ended {
    pub sessions: usize,
    pub withdrawn: Vec<Withdrawing>,
}

/// What the owner says an issuer is.
#[derive(Clone, Debug, Default)]
pub struct Named {
    pub keys: Vec<String>,
    pub vouches: Vec<String>,
    /// How long a session it opens lasts, as `8h` or `2d`; a day where nothing is said.
    pub session: Option<String>,
}

/// Why `name` may not be an issuer's, if it may not: it is said in events
/// and kept as whose an account is.
fn misnamed(name: &str) -> Option<String> {
    let mut letters = name.chars();
    let right = letters.next().is_some_and(|first| first.is_ascii_lowercase() || first.is_ascii_digit())
        && letters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
        && name.len() <= 64;
    (!right).then(|| {
        format!(
            "`{name}` cannot be an issuer's name: use lowercase letters, digits, `-` and `_`, beginning with a \
             letter or a digit, such as `acme`"
        )
    })
}

fn read_issuer(row: &rusqlite::Row<'_>) -> rusqlite::Result<Issuer> {
    let list = |text: String| serde_json::from_str::<Vec<String>>(&text).unwrap_or_default();
    let keys = list(row.get(1)?);
    Ok(Issuer {
        name: row.get(0)?,
        refused: unbelieved(&keys),
        keys,
        vouches: list(row.get(2)?),
        session: row.get(3)?,
        cut: list(row.get(4)?),
        by: row.get(5)?,
        created: row.get(6)?,
    })
}

const ISSUER: &str = "name, keys, vouches, session, cut, made_by, created";

fn every_issuer(connection: &rusqlite::Connection) -> rusqlite::Result<Vec<Issuer>> {
    let mut statement = connection.prepare(&format!("SELECT {ISSUER} FROM issuers ORDER BY name"))?;
    let rows = statement.query_map([], read_issuer)?;
    rows.collect()
}

fn one_issuer(connection: &rusqlite::Connection, name: &str) -> rusqlite::Result<Option<Issuer>> {
    optional(connection.query_row(
        &format!("SELECT {ISSUER} FROM issuers WHERE name = ?1"),
        [name],
        read_issuer,
    ))
}

/// The accounts `issuer` vouched for, each with its subject and the address
/// the issuer gave (none where it gave none).
fn its_accounts(
    connection: &rusqlite::Connection,
    issuer: &str,
) -> rusqlite::Result<Vec<(String, String, Option<String>)>> {
    let mut statement = connection.prepare(
        "SELECT id, json_extract(external, '$[1]'), email FROM accounts \
         WHERE external IS NOT NULL AND json_extract(external, '$[0]') = ?1",
    )?;
    let rows = statement.query_map([issuer], |row| {
        let email: String = row.get(2)?;
        let given = (!email.ends_with(&format!("@{NO_ADDRESS}"))).then_some(email);
        Ok((row.get(0)?, row.get(1)?, given))
    })?;
    rows.collect()
}

/// Ends every session of `accounts` in the write it is handed: the digests
/// of the sessions ended, and the keys in use those accounts made, to be
/// withdrawn once it is written.
fn cut_off(
    connection: &rusqlite::Connection,
    accounts: &[String],
) -> rusqlite::Result<(Vec<String>, Vec<String>)> {
    let (mut sessions, mut keys) = (Vec::new(), Vec::new());
    for account in accounts {
        let mut statement = connection.prepare("SELECT token FROM sessions WHERE account = ?1")?;
        sessions.extend(
            statement
                .query_map([account], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?,
        );
        connection.execute("DELETE FROM sessions WHERE account = ?1", [account])?;
        let mut statement = connection.prepare(
            "SELECT id FROM credentials WHERE kind = 'key' AND subject = ?1 AND revoked IS NULL ORDER BY created",
        )?;
        keys.extend(
            statement
                .query_map([account], |row| row.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?,
        );
    }
    Ok((sessions, keys))
}

impl Identity {
    /// Every issuer named, for whoever manages the factory.
    pub async fn issuers(&self, by: &Principal) -> Result<Vec<Issuer>> {
        by.require("admin")?;
        self.journal.db().call(|connection| every_issuer(connection)).await
    }

    /// Names the issuer `name` as `named` says, or says it again otherwise,
    /// as `by`, who manages the factory and is elevated: whatever an issuer
    /// is, it lets people in. Whether it was made, and what saying it again
    /// took away: a key no longer among its keys ends every session its
    /// accounts have and withdraws their keys, since that key may have been
    /// stolen; what it may vouch for narrowed does so for the accounts it no
    /// longer covers.
    pub async fn put_issuer(
        &self,
        name: &str,
        named: Named,
        by: &Principal,
    ) -> Result<(Issuer, bool, Ended)> {
        by.require("admin")?;
        by.require("elevated:grant")?;
        if let Some(why) = misnamed(name) {
            return Err(Error::invalid(why));
        }
        let mut keys: Vec<String> = Vec::new();
        for said in &named.keys {
            let key = stated::key_text(&stated::key_of(said)?);
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        if keys.is_empty() || keys.len() > MOST_KEYS {
            return Err(Error::invalid(format!(
                "an issuer is named with its public key (`--key`), and at most {MOST_KEYS}: one, and the next \
                 while it changes keys"
            )));
        }
        let mut vouches: Vec<String> = Vec::new();
        for said in &named.vouches {
            let word = stated::vouch_word(said)?;
            if !vouches.contains(&word) {
                vouches.push(word);
            }
        }
        if vouches.is_empty() || vouches.len() > MOST_VOUCHES {
            return Err(Error::invalid(format!(
                "say whom the issuer may vouch for (`--vouch`): `any`, a domain as `@example.com`, or addresses, \
                 at most {MOST_VOUCHES}"
            )));
        }
        let session = match named.session.as_deref().map(str::trim).filter(|said| !said.is_empty()) {
            None => SESSION_MS,
            Some(said) => {
                let lasts = kernel::duration::parse(said).map(|ms| ms as i64).unwrap_or(-1);
                if !(SESSION_LEAST_MS..=SESSION_MOST_MS).contains(&lasts) {
                    return Err(Error::invalid(format!(
                        "`{said}` is not how long a session an issuer opens lasts: say from 5m to 30d, as 8h or 2d"
                    )));
                }
                lasts
            }
        };
        let (name, actor, now) = (name.to_string(), crate::given::actor_of(by), self.journal.now_ms());
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let all = every_issuer(transaction)?;
            if let Some(other) =
                all.iter().find(|other| other.name != name && other.keys.iter().any(|key| keys.contains(key)))
            {
                return Ok(Err(Error::conflict(format!(
                    "the issuer `{}` holds that key already: one key speaks for one issuer, or what it signs \
                     would be either's",
                    other.name
                ))));
            }
            let was = all.into_iter().find(|one| one.name == name);
            let cut_list = was.as_ref().map(|was| was.cut.clone()).unwrap_or_default();
            let reached: Vec<String> = match &was {
                None => Vec::new(),
                Some(was) => {
                    let lost_key = was.keys.iter().any(|key| !keys.contains(key));
                    its_accounts(transaction, &name)?
                        .into_iter()
                        .filter(|(_, _, email)| lost_key || !stated::vouched(&vouches, email.as_deref()))
                        .map(|(account, _, _)| account)
                        .collect()
                }
            };
            let issuer = Issuer {
                name: name.clone(),
                keys,
                vouches,
                session,
                cut: cut_list,
                by: was.as_ref().map(|was| was.by.clone()).unwrap_or_else(|| actor.clone()),
                created: was.as_ref().map(|was| was.created).unwrap_or(now),
                refused: None,
            };
            let list = |words: &[String]| serde_json::to_string(words).unwrap_or_default();
            transaction.execute(
                "INSERT INTO issuers (name, keys, vouches, session, cut, made_by, created) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
                 ON CONFLICT (name) DO UPDATE SET keys = ?2, vouches = ?3, session = ?4",
                params![
                    issuer.name,
                    list(&issuer.keys),
                    list(&issuer.vouches),
                    issuer.session,
                    list(&issuer.cut),
                    issuer.by,
                    issuer.created
                ],
            )?;
            let (sessions, ids) = cut_off(transaction, &reached)?;
            let said = json!({
                "issuer": issuer.name, "made": was.is_none(), "keys": issuer.keys.len(),
                "vouches": issuer.vouches, "session": issuer.session,
                "sessions": sessions.len(), "withdrawn": ids.len(),
            });
            writing.say("identity.issuer.set", Source::actor(actor), said)?;
            Ok(Ok((issuer, was.is_none(), sessions, ids)))
        });
        let (issuer, made, sessions, ids) = wrote.await?.0?;
        let ended = self.ended(sessions, ids, by).await?;
        Ok((issuer, made, ended))
    }

    /// Takes the issuer `name` away, as `by`, who manages the factory: from
    /// then nobody is signed in by its word, every session its accounts have
    /// ends and every key they made is withdrawn. Its accounts stay, with
    /// what they did; an issuer named again by this name speaks for them
    /// again.
    pub async fn remove_issuer(&self, name: &str, by: &Principal) -> Result<Ended> {
        by.require("admin")?;
        let (name, actor) = (name.to_string(), crate::given::actor_of(by));
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            if one_issuer(transaction, &name)?.is_none() {
                return Ok(Err(Error::not_found(format!("there is no issuer called `{name}` here"))));
            }
            transaction.execute("DELETE FROM issuers WHERE name = ?1", [&name])?;
            transaction.execute("DELETE FROM issued_nonces WHERE issuer = ?1", [&name])?;
            let accounts: Vec<String> =
                its_accounts(transaction, &name)?.into_iter().map(|one| one.0).collect();
            let (sessions, ids) = cut_off(transaction, &accounts)?;
            let said = json!({ "issuer": name, "sessions": sessions.len(), "withdrawn": ids.len() });
            writing.say("identity.issuer.removed", Source::actor(actor), said)?;
            Ok(Ok((sessions, ids)))
        });
        let (sessions, ids) = wrote.await?.0?;
        self.ended(sessions, ids, by).await
    }

    /// Cuts the account `account` (its id or address) off from signing in
    /// by the word of `name`, its issuer, or lets it back (`cut` false), as
    /// `by`, who manages the factory: elevated to let it back, since that
    /// lets somebody in. Cut, every session it has ends and every key it
    /// made is withdrawn.
    pub async fn cut_issued(&self, name: &str, account: &str, cut: bool, by: &Principal) -> Result<Ended> {
        by.require("admin")?;
        if !cut {
            by.require("elevated:grant")?;
        }
        let (name, account, actor) =
            (name.to_string(), account.trim().to_lowercase(), crate::given::actor_of(by));
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            let Some(issuer) = one_issuer(transaction, &name)? else {
                return Ok(Err(Error::not_found(format!("there is no issuer called `{name}` here"))));
            };
            let found = its_accounts(transaction, &name)?.into_iter().find(|(id, _, _)| id.to_lowercase() == account);
            let found = match found {
                Some(found) => Some(found),
                None => {
                    let by_address: Option<String> = optional(transaction.query_row(
                        "SELECT id FROM accounts WHERE email = ?1",
                        [&account],
                        |row| row.get(0),
                    ))?;
                    let theirs = its_accounts(transaction, &name)?;
                    by_address.and_then(|id| theirs.into_iter().find(|(one, _, _)| *one == id))
                }
            };
            let Some((id, subject, _)) = found else {
                return Ok(Err(Error::not_found(format!(
                    "`{account}` is no account the issuer `{name}` vouched for: name one by its id or its address"
                ))));
            };
            let mut list = issuer.cut.clone();
            list.retain(|one| *one != subject);
            if cut {
                list.push(subject.clone());
            }
            transaction.execute(
                "UPDATE issuers SET cut = ?2 WHERE name = ?1",
                params![name, serde_json::to_string(&list).unwrap_or_default()],
            )?;
            let (sessions, ids) = match cut {
                true => cut_off(transaction, std::slice::from_ref(&id))?,
                false => (Vec::new(), Vec::new()),
            };
            let said = json!({
                "issuer": name, "account": id, "subject": subject, "cut": cut,
                "sessions": sessions.len(), "withdrawn": ids.len(),
            });
            writing.say("identity.issuer.cut", Source::actor(actor), said)?;
            Ok(Ok((sessions, ids)))
        });
        let (sessions, ids) = wrote.await?.0?;
        self.ended(sessions, ids, by).await
    }

    /// What cutting off came to, once it is written: the elevations of the
    /// sessions ended ended too, whatever goes on answering them told to ask
    /// again, and each key withdrawn as `by`, with the keys made with it.
    async fn ended(&self, sessions: Vec<String>, keys: Vec<String>, by: &Principal) -> Result<Ended> {
        for hash in &sessions {
            self.end_session(hash, "its issuer's word was taken back").await?;
        }
        if !sessions.is_empty() {
            self.say_withdrawn();
        }
        let mut withdrawn: Vec<Withdrawing> = Vec::new();
        for id in keys {
            // One made with another withdrawn here went with it.
            if withdrawn.iter().any(|done| done.all().any(|one| one.id == id)) {
                continue;
            }
            withdrawn.push(self.withdraw_key(&id, by, false).await?);
        }
        Ok(Ended { sessions: sessions.len(), withdrawn })
    }

    /// Signs in whoever the statement `text` names, where an issuer named
    /// here signed it for this factory (`audience`, its id for issuers) and
    /// every check of it holds: the session it opens, and the issuer's name.
    pub async fn sign_in_issued(&self, text: &str, audience: &str) -> Result<(SignedIn, String)> {
        let read = stated::read(text)?;
        let key = stated::key_text(&read.key);
        let issuers = self.journal.db().call(|connection| every_issuer(connection)).await?;
        let Some(issuer) = issuers.into_iter().find(|one| one.keys.contains(&key)) else {
            return Err(Error::unauthenticated(format!(
                "no issuer here holds the key that statement names ({}…): the factory's owner names one with \
                 `{} issuer add <name> --key <key>`",
                &key[..12],
                brand::CLI
            )));
        };
        if !read.signed_by_its_key() {
            return Err(Error::unauthenticated(
                "that statement's signature is not its key's: it was changed after it was signed, or signed with \
                 another key than the one it names",
            ));
        }
        let said = read.said()?;
        if said.aud != audience {
            return Err(Error::unauthenticated(format!(
                "that statement is for the factory `{}`, and this one is `{audience}`: the issuer is to make one \
                 for this factory's id, which `{} issuer list` says",
                said.aud,
                brand::CLI
            )));
        }
        stated::timely(&said, self.journal.now_ms())?;
        if !stated::vouched(&issuer.vouches, said.email.as_deref()) {
            return Err(Error::denied(format!(
                "the issuer `{}` may vouch for {}, and that statement is for {}: the factory's owner says whom it \
                 may vouch for (`--vouch`)",
                issuer.name,
                issuer.vouches.join(", "),
                said.email
                    .as_deref()
                    .map(|email| email.to_lowercase())
                    .unwrap_or_else(|| "somebody with no address".into())
            )));
        }
        if issuer.cut.contains(&said.sub) {
            return Err(Error::denied(format!(
                "the factory's owner cut `{}` off from signing in by the word of `{}`: nobody is signed in by it",
                said.sub, issuer.name
            )));
        }
        self.open_issued(issuer, key, said).await
    }

    /// The account and session a checked statement comes to, in one write
    /// with its nonce kept and the sign-in said: one refused leaves nothing.
    async fn open_issued(&self, issuer: Issuer, key: String, said: Said) -> Result<(SignedIn, String)> {
        let email = match said.email.as_deref().map(str::trim).filter(|email| !email.is_empty()) {
            Some(email) => normalise_email(email)?,
            None => {
                let whose = digest(&serde_json::json!([issuer.name, said.sub]).to_string());
                format!("{}@{NO_ADDRESS}", &whose[..16])
            }
        };
        let now = self.journal.now_ms();
        let made = Account {
            id: self.journal.new_id("acct"),
            email,
            name: said.name.trim().to_string(),
            role: String::new(),
            created: now,
            given: Vec::new(),
        };
        let token = format!("ses_{}", kernel::id::secret());
        let hash = digest(&token);
        let membered = self.membered.clone();
        let wrote = self.journal.write(move |writing| {
            let transaction = writing.transaction();
            // Said again among the rows as they are now: an issuer taken
            // away, or this key taken from it, since it was read signs
            // nobody in.
            let still = one_issuer(transaction, &issuer.name)?.is_some_and(|now| {
                now.keys.contains(&key)
                    && !now.cut.contains(&said.sub)
                    && stated::vouched(&now.vouches, said.email.as_deref())
            });
            if !still {
                return Ok(Err(Error::unauthenticated(format!(
                    "the issuer `{}` was taken away, or changed so that it no longer vouches for this, as the \
                     statement was read: nobody is signed in by it",
                    issuer.name
                ))));
            }
            transaction.execute("DELETE FROM issued_nonces WHERE expires <= ?1", [now])?;
            let used: i64 = transaction.query_row(
                "SELECT count(*) FROM issued_nonces WHERE issuer = ?1 AND nonce = ?2",
                params![issuer.name, said.nonce],
                |row| row.get(0),
            )?;
            if used > 0 {
                return Ok(Err(Error::unauthenticated(
                    "that statement was used already: each signs somebody in once, so ask the issuer for another",
                )));
            }
            let found = crate::outside::theirs_or_made(
                writing,
                &membered,
                (&issuer.name, &said.sub),
                made,
            )?;
            let (account, was_made) = match found {
                Ok(found) => found,
                Err(refused) => return Ok(Err(refused)),
            };
            let transaction = writing.transaction();
            // Kept until a minute past its expiry, which is as long as a
            // clock a minute behind could still take it.
            let kept_until = (said.exp + stated::AHEAD_S) * 1000;
            transaction.execute(
                "INSERT INTO issued_nonces (issuer, nonce, expires) VALUES (?1, ?2, ?3)",
                params![issuer.name, said.nonce, kept_until],
            )?;
            transaction.execute(
                "INSERT INTO sessions (token, account, created, expires) VALUES (?1, ?2, ?3, ?4)",
                params![hash, account.id, now, now + issuer.session],
            )?;
            let told = json!({
                "account": account.id, "issuer": issuer.name, "subject": said.sub, "made": was_made,
            });
            writing.say("identity.issued", Source::actor(format!("user:{}", account.id)), told)?;
            Ok(Ok((account, issuer.name)))
        });
        let (account, name) = wrote.await?.0?;
        Ok((SignedIn { account, token, page: None }, name))
    }
}

/// A seed of 32 bytes read as base64url, for whoever signs as an issuer
/// from here (`issuer sign`).
pub fn seed_of(text: &str) -> Result<link::signed::Signer> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(text.trim())
        .map_err(|_| Error::invalid("an issuer's private key is its 32-byte seed in base64url"))?;
    link::signed::Signer::from_seed(&bytes).map_err(|why| Error::invalid(why.message))
}

/// A new seed for an issuer's key, in base64url: what `issuer keypair` writes
/// for whoever signs as an issuer from here. Made of 256 random bits.
pub fn new_seed() -> String {
    use sha2::Digest;
    let bytes = sha2::Sha256::digest(kernel::id::secret().as_bytes());
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}
