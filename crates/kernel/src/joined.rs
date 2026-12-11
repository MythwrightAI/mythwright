//! What an agent that joined a factory from this machine is kept as, in
//! plain functions: the file an address is kept under, a name that is an
//! agent's, and how one joins, said where a credential is not kept. What
//! keeps and reads the files is the command line's (`cli::joined`); these
//! moved here to keep that crate under its size.

/// What an address is called in the name of a file.
pub fn slug(url: &str) -> String {
    let plain = url.trim_end_matches('/').to_lowercase().replacen("://", "-", 1);
    plain.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { '-' }).collect()
}

/// A name that is an agent's: what a factory makes of any, and so
/// nothing that leads out of the folder the credentials are kept in. `cli`
/// is what the command is called (`brand::CLI`, which this crate knows not).
pub fn named<'a>(name: &'a str, cli: &str) -> Result<&'a str, String> {
    match !name.is_empty() && crate::text::slug(name) == name {
        true => Ok(name),
        false => Err(format!(
            "`{name}` is not an agent's name: one is lowercase letters, digits and dashes, as `{cli} agent list` \
             says it"
        )),
    }
}

/// How one joins, said wherever a credential is asked for and not kept; `cli` as for [`named`].
pub fn join(url: &str, cli: &str) -> String {
    format!(
        "An agent joins with the invitation made for it (`{cli} agent invite <name>`, by whoever may add agents \
         there): `{cli} agent join --url {url}`"
    )
}
