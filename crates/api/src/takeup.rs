//! What a daemon takes up as it starts, once it answers and before its door
//! opens to what changes anything (`resuming`): each part in its order, each
//! slow one a phase of its own (`served::started`).

use kernel::Result;

use crate::{App, byhand, renamed, resuming};

/// Takes up what the daemon was doing when it stopped, saying how far it
/// has come as it goes (`resuming`): how many instances it took up.
pub(crate) async fn take_up(app: &App) -> Result<usize> {
    use resuming::Doing;
    // A project's folder a stop cut off in the middle of moving is where
    // it is going before anything that works in it is begun.
    folders::project_folder::take_up(&app.studio).await;
    // And a project's id that was carried as it started answers by its old id too, said in its channel.
    renamed::take_up(&app.studio).await;
    app.resuming.mark("project folders");
    // What was running is found before anything is resumed, so resumed
    // steps find their services where they left them.
    app.resuming.now(Doing::Services);
    app.hosting.resume().await?;
    app.resuming.mark("services");
    app.resuming.now(Doing::Processes);
    // A visual whose blueprint is over and never said how it came out is said failed, before anything runs again.
    let topics = topics::Topics::new(app.journal.clone(), app.studio.clone(), Some(app.engine.clone()));
    let _ = topics.left_making().await;
    app.resuming.mark("visuals");
    // A card given to an external agent is told in its box (`agents::given`), from before anything resumed gives one.
    app.agents.follow_given().await;
    setup::borrowed::withdraw(&app.engine, &app.studio).await?;
    let resumed = app.engine.resume().await?;
    app.resuming.mark("instances");
    // A turn left in hand whose asker was over before the daemon stopped
    // is asked for again by nobody: it is let go of before it is begun.
    app.agents.let_go_of_the_gone(&app.engine).await;
    app.resuming.now(Doing::Agents);
    app.agents.start();
    app.resuming.mark("agents");
    // A project whose work was being stopped, or started again, as the daemon went down is brought to where it was going.
    app.engine.finish_holds().await;
    // An agent added by hand before agents had a text of their own
    // is given its text, once ([`byhand::take_up`]).
    byhand::take_up(&app.engine, &app.agents).await;
    app.resuming.mark("agents added by hand");
    // A fleet an upgrade left on older stages is arranged again, all of them at once ([`setup::rearranged`]).
    setup::rearranged::take_up(&app.engine, &app.journal, &app.studio).await;
    app.resuming.mark("fleets arranged again");
    // A slot that has come to say otherwise of what its program may do
    // than what brings it up is set again by that ([`setup::followed`]).
    setup::followed::take_up(&app.engine, &app.agents, &app.journal).await;
    app.resuming.mark("agents set again");
    // An agent from before agents activated blueprints is given those its slot activates (decision 0026).
    app.agents.activate_owed(&app.engine).await;
    app.resuming.mark("what agents activate");
    setup::retired::take_up(&app.engine, &app.studio, &app.journal).await;
    app.resuming.mark("retired blueprints");
    // A project added and never set up, the daemon having stopped between the two, is set up now ([`setup::owed`]).
    setup::owed::take_up(&app.engine, &app.studio, &app.journal).await;
    app.resuming.mark("projects owed their setting up");
    // A board made by an earlier version is given the table of its
    // kinds ([`setup::kinds`]) and of its releases, empty
    // ([`setup::released`]), and a project's features become cards of
    // its board ([`setup::featured`]), before the board is grown: a card's
    // kind names a row of that table, and the cards a feature made name
    // the card it became. Kinds from before a kind had a description are
    // given one, said as such ([`setup::kinds::described`]).
    setup::kinds::take_up(&app.engine, &app.studio).await;
    setup::released::take_up(&app.engine, &app.studio).await;
    setup::featured::take_up(&app.engine, &app.studio).await;
    setup::kinds::described(&app.engine, &app.studio).await;
    // A project's fleet and board made by an earlier version are given
    // the fields they now declare, once ([`setup::grown`]).
    setup::grown::take_up(&app.engine, &app.studio, &app.journal).await;
    setup::featured::kinded(&app.engine, &app.studio).await;
    app.resuming.mark("boards");
    // Last: resumed steps for other devices are waiting by the time the
    // links come back, and this device's own hub finds it ready.
    app.gateway.start().await?;
    app.resuming.mark("devices");
    Ok(resumed)
}
