//! What a conductor that starts on the data of a program that ran texts
//! writes, once, to carry what is alive over to what took those texts'
//! places (`conductor`'s start): an instance of a text a behaviour stands
//! in for takes the behaviour where it is, and a project's own text that
//! is no longer run hands what it started up to the top and ends.

use journal::Prepared;
use kernel::Result;
use rusqlite::params;

use crate::store::{Definition, Store, record_version};
use crate::together::{Say, said};

impl Store {
    /// Gives an instance the behaviour `named` (`name@version`) in place
    /// of the text it ran, where it is, as one write with what is said of
    /// it: its key, parent, params, state, status, children and handlers'
    /// places are left as they are, and it is called by the behaviour's
    /// name from here on, as an instance of one is.
    pub async fn carry_to_behaviour(
        &self,
        id: &str,
        named: &str,
        definition: Definition,
        now: i64,
        says: Vec<Say>,
    ) -> Result<()> {
        let (id, named) = (id.to_string(), named.to_string());
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                let text = record_version(transaction, &id, None, &definition, now)?;
                transaction.execute_kept(
                    "UPDATE instances SET behaviour = ?2, revision = ?3, source = '', text = ?4, updated = ?5
                     WHERE id = ?1",
                    params![id, named, definition.revision, text, now],
                )?;
                said(writing, &says)
            })
            .await
            .map(|_| ())
    }

    /// Ends an instance whose text is no longer run, with `note` saying
    /// why, after handing each of `children` up to the top under the key
    /// it is given there: what it started goes on as the project's own.
    /// One write, with what is said of it.
    pub async fn hand_up(
        &self,
        id: &str,
        children: Vec<(String, String)>,
        note: String,
        now: i64,
        says: Vec<Say>,
    ) -> Result<()> {
        let id = id.to_string();
        self.journal
            .write(move |writing| {
                let transaction = writing.transaction();
                for (child, key) in &children {
                    transaction.execute_kept(
                        "UPDATE instances SET parent = NULL, key = ?2, updated = ?3 WHERE id = ?1",
                        params![child, key, now],
                    )?;
                }
                let written = transaction.execute_kept(
                    "UPDATE instances SET status = 'stopped', error = ?2, updated = ?3, owes = NULL, hooks = NULL
                     WHERE id = ?1 AND status IN ('starting', 'active')",
                    params![id, note, now],
                )?;
                if written == 1 {
                    said(writing, &says)?;
                }
                Ok(())
            })
            .await
            .map(|_| ())
    }
}
