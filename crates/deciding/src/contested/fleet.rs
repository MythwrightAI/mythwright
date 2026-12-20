//! Resolve the fleet as declared, including agents that have yet to start.

use kernel::{Error, Principal, Result};
use std::collections::BTreeSet;
use studio::{Collections, models::contest};

use super::ways::{Member, Setup};

pub(super) async fn members(tables: &Collections, project: &str, by: &Principal) -> Result<Vec<Member>> {
    let Some(table) = tables.find(project, "agents").await? else { return Ok(Vec::new()) };
    table.may_read(by)?;
    let mut seen = BTreeSet::new();
    let mut members = Vec::new();
    for row in tables.records(&table).await? {
        table.may_read_row(&row.id, &row.data, by)?;
        let (title, role, count) = contest::group(&row.data);
        if !seen.insert(title.to_string()) {
            continue;
        }
        let group = crate::counted::counted(&format!("{project}-{title}"), &role, count, 0, "")
            .map_err(Error::invalid)?;
        members.extend(group.names.into_iter().map(|name| Member { name, role: role.clone() }));
    }
    Ok(members)
}

/// Check only what is known before a contest has a record number.
pub async fn check(
    tables: &Collections,
    project: &str,
    test: contest::Contest,
    known: Vec<String>,
    by: &Principal,
) -> Result<()> {
    let setup = Setup {
        contenders: test.contenders,
        judges: if test.judges.is_empty() { "reviewer".into() } else { test.judges },
        shadow: test.shadow,
        compared: test.compared,
        known,
        members: members(tables, project, by).await?,
        ..Default::default()
    };
    super::ways::resolve(&setup, true).map_err(Error::invalid)?;
    Ok(())
}
