//! Whose an agent on the built-in assistant is, asked of what is running,
//! for what it is told to do to be given a program that can do work
//! (`extensions::real`, which says it).

use runner::Engine;

pub use extensions::real::{CELL, Whose, how};

use crate::{Agents, Brought, Slot};

impl Agents {
    /// Whose `slot` is, asked of what is running now.
    pub(crate) async fn whose(&self, slot: &Slot, engine: &Engine) -> Whose {
        let holder = match self.brought_by(&slot.name, engine).await {
            Err(_) => return Whose::Unasked,
            Ok(Brought::By(holder)) => holder,
            // Its own text, applied for it by hand, is said again the same way.
            Ok(Brought::Nobody | Brought::Own(_)) => return Whose::Hand,
        };
        for (dash, _) in holder.key.match_indices('-') {
            let named = &holder.key[dash + 1..];
            let Ok((table, record)) = self.inner.studio.collections.record(named).await else { continue };
            if Some(&table.project) == slot.project.as_ref() && table.field(CELL).is_some() {
                return Whose::Row(record.id);
            }
        }
        Whose::Held(slot.project.clone())
    }
}
