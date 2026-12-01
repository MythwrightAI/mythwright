//! Who is asked what before a block is run, decided from plain values.
//!
//! Three things are asked of a person once, and kept (`code_allowed`):
//!
//! - **open**: where no wall is held (a factory started with `--walls off`,
//!   or a system that has none, Windows and macOS), a block runs as whoever
//!   runs the daemon, seeing all they see. Asked once, as an agent's
//!   program with no wall is said to see the machine.
//! - **gpu**: a runner that needs the GPU is given its devices through the
//!   wall, which nothing else run there is; asked once.
//! - **theirs**: a block of a page somebody else wrote in (another person,
//!   an agent, a program outside the factory) is asked of once for each
//!   text of it: a block they change is asked of again.
//!
//! An agent is asked nothing, since nobody is there to answer: it is given
//! what running a block takes by whoever gave it the scope, and it is
//! refused where a person would be asked about the wall or the GPU.

/// What is asked before a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Open,
    Gpu,
    Theirs,
}

impl Ask {
    /// The word it is answered with (`allow`), and kept by.
    pub fn word(self) -> &'static str {
        match self {
            Ask::Open => "open",
            Ask::Gpu => "gpu",
            Ask::Theirs => "theirs",
        }
    }

    /// What it says to the person asked.
    pub fn said(self, holder: &str) -> String {
        match self {
            Ask::Open => format!(
                "No wall is held here ({holder}): the block would run as whoever runs the daemon, seeing and \
                 changing whatever they can, with the network. Run blocks here anyway? You are asked once."
            ),
            Ask::Gpu => {
                "This block runs on the GPU: its devices are given to it through the wall, which nothing \
                 else run here is given. Allow GPU runs? You are asked once."
                    .to_string()
            }
            Ask::Theirs => {
                "Somebody else wrote on this page. Read the block before you run it: it runs behind the \
                 wall, as you. You are asked once for each block as it is written now."
                    .to_string()
            }
        }
    }
}

/// What is known as a block is about to run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asking {
    /// Whoever asks is an agent (or a device): nobody to answer.
    pub agent: bool,
    /// A wall is held around the run.
    pub walled: bool,
    /// The runner needs the GPU.
    pub gpu: bool,
    /// Somebody other than whoever asks wrote on the page, or it is not known who did.
    pub theirs: bool,
    /// What they allowed before, or allow now.
    pub allowed_open: bool,
    pub allowed_gpu: bool,
    pub allowed_theirs: bool,
}

/// What is to be done before the run: nothing, ask, or refuse with a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Before {
    Run,
    Ask(Ask),
    Refuse(String),
}

/// The first thing to be asked, in the order it would matter: where it
/// runs, what it is given, whose it is.
pub fn before(asking: Asking) -> Before {
    if !asking.walled && !asking.allowed_open {
        return match asking.agent {
            true => Before::Refuse(
                "No wall is held here, and a block is run for an agent only behind one: run it as a person, who is \
                 asked once whether to run blocks with no wall."
                    .into(),
            ),
            false => Before::Ask(Ask::Open),
        };
    }
    if asking.gpu && !asking.allowed_gpu {
        return match asking.agent {
            true => Before::Refuse(
                "This block runs on the GPU, which is given only to a run a person asked for once they allowed GPU \
                 runs."
                    .into(),
            ),
            false => Before::Ask(Ask::Gpu),
        };
    }
    if asking.theirs && !asking.allowed_theirs && !asking.agent {
        return Before::Ask(Ask::Theirs);
    }
    Before::Run
}

/// Whether a page somebody wrote in is somebody else's to `asker`: anybody
/// else among its writers, or a writer not known (a program outside the
/// factory, a page whose writers are not kept).
pub fn theirs(asker: &str, writers: Option<&[Option<String>]>) -> bool {
    match writers {
        None => true,
        Some(writers) => writers.iter().any(|writer| writer.as_deref() != Some(asker)),
    }
}
