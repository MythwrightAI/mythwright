//! What a slot lets its agent's program do unasked beyond its work and its
//! mode, and who may let it: go on without the daemon, use the web, and run
//! the commands it names under `edit` ([`crate::commands`]). Each is as said,
//! and unsaid as the slot had it; and turning one on, or naming a command it
//! did not have, takes being allowed to run commands here (`shell`), while
//! turning it off again, or saying anything else of one, takes nothing more.
//! It came out of `agents` (`Agents::outlives_of`, `web_of`) when that crate
//! was at its ceiling: none of it asks anything of an agent.

use kernel::{Error, Principal, Result};

/// Whether a slot's program goes on without the daemon: as `said`, and
/// unsaid as it `was`; a new slot's does not.
///
/// One that goes on works while no daemon is there, with nobody watching
/// and nobody able to stop it through the daemon. Turning that on is
/// letting a program at this device as taking a wall away is.
pub fn outlives(said: Option<bool>, was: bool, by: &Principal) -> Result<bool> {
    let outlives = said.unwrap_or(was);
    if outlives && !was && !by.can("shell") {
        return Err(Error::denied(format!(
            "an agent whose program goes on without the daemon works with nobody watching while the daemon is \
             down, and turning that on takes `shell`, which {} does not hold. Leave it off (`outlives: off`), or \
             ask someone who holds `shell`",
            by.name
        )));
    }
    Ok(outlives)
}

/// Whether a slot's program may use the web unasked: as `said`, and unsaid
/// as it `was`; a new slot's may not.
///
/// A wall does not hold the network, which is the device's, so what keeps
/// such a program from the web is only its own asking leave of somebody who
/// is not there. Letting it look things up and fetch pages by itself lets it
/// bring in whatever a page says and send out whatever it puts in a search
/// or an address: of a kind with showing it more of the device.
pub fn web(said: Option<bool>, was: bool, by: &Principal) -> Result<bool> {
    let web = said.unwrap_or(was);
    if web && !was && !by.can("shell") {
        return Err(Error::denied(format!(
            "an agent whose program may use the web unasked brings in whatever a page says and sends out whatever \
             it looks for, and turning that on takes `shell`, which {} does not hold. Leave it off (`web: off`), \
             or ask someone who holds `shell`",
            by.name
        )));
    }
    Ok(web)
}

/// The commands a slot's program may run unasked under `edit`: as `said`,
/// each checked ([`crate::commands::checked`]), and unsaid as they `were`. A
/// command that runs the project's own code (`npm test`) runs whatever the
/// agent wrote there, so naming one it was not let run takes `shell`, as
/// `full` does.
pub fn commands(said: Option<&[String]>, were: &[String], by: &Principal) -> Result<Vec<String>> {
    let Some(said) = said else { return Ok(were.to_vec()) };
    let commands = crate::commands::checked(said).map_err(Error::invalid)?;
    if let Some(new) = commands.iter().find(|one| !were.contains(one))
        && !by.can("shell")
    {
        return Err(Error::denied(format!(
            "letting an agent run `{new}` unasked lets it run whatever that command runs, the project's own code it \
             may have changed included, and that takes `shell`, which {} does not hold. Ask someone who holds \
             `shell`",
            by.name
        )));
    }
    Ok(commands)
}
