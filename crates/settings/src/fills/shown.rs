//! A table a pipeline fills shown as its contract says (`[[views]]`, card 1097): the views it is made with, and, as a
//! contract is set again over a table its pipelines alone keep, the views it says now in place of those it said before.
//! A table made by an earlier contract, or before a contract could say its views, is given them by setting it again,
//! as it is given a column it lacks (`super::grown`).

use kernel::{Error, Principal, Result};
use studio::Studio;
use typed::contract::Contract;
use typed::{Spec, View};

/// The views `contract` declares, read as its table is declared with them, each checked against the fields the
/// contract gives it: what each draws and goes by is what those fields are, said as it is set and not as its table
/// is first made. None where it says none.
pub(super) fn declared(contract: &Contract) -> Result<Vec<View>> {
    if contract.views.is_empty() {
        return Ok(Vec::new());
    }
    let declared = super::declared(contract);
    let spec = Spec::read(&declared["fields"], &declared["views"], None)?;
    for view in &spec.views {
        view.check(&spec.fields)?;
        view.shows(&spec.fields)?;
    }
    Ok(spec.views)
}

/// Shows the table `contract` fills as it says: each view it declares in place of the one of that name declared
/// before, one somebody saved standing where it is, and those declared before and no longer said taken away
/// (`typed::whose::kept_over`, as a blueprint's table declared again keeps them). A sentence where that changed
/// anything. A contract that says no view changes none, nor one of a table people write, nor where `by` may not
/// change its columns.
pub(super) async fn shown(
    studio: &Studio,
    project: &str,
    contract: &Contract,
    by: &Principal,
) -> Result<Vec<String>> {
    let views = declared(contract)?;
    let name = kernel::text::slug(&contract.fills);
    let Some(table) = studio.collections.find(project, &name).await? else { return Ok(Vec::new()) };
    if views.is_empty() || table.shown.written_by_hand() || !by.can(kernel::added::SCOPE) {
        return Ok(Vec::new());
    }
    let over = |now: &[View], fields: &[typed::Field], views: Vec<View>| {
        let saved = now.iter().filter(|view| view.saved && view.check(fields).is_ok()).cloned().collect();
        typed::whose::kept_over(views, saved)
    };
    if over(&table.views, &table.fields, views.clone()) == table.views {
        return Ok(Vec::new());
    }
    for view in &views {
        view.check(&table.fields)?;
        view.shows(&table.fields)?;
    }
    let names: Vec<String> = views.iter().map(|view| format!("`{}`", view.name)).collect();
    let first = views.first().cloned().ok_or_else(|| Error::invalid("a contract's views say none"))?;
    studio
        .collections
        .change_views(project, &name, by, move |collection| {
            collection.views = over(&collection.views, &collection.fields, views);
            Ok((first, Vec::new()))
        })
        .await?;
    Ok(vec![format!("`{name}` is shown as its contract says: {}.", names.join(", "))])
}
