//! The factory's own loading screen: `start/booting.svg` of the
//! application project, and beside it, if there is one, `start/booting.css`,
//! which the daemon writes into the client's page as it serves it, in place
//! of the product's mark on the screen shown while the client starts. So it
//! is there from the page's first frame, with no request of its own and
//! before anything of the client has run.
//!
//! It is the factory's alone, as its own stylesheet is (`styled`): nothing
//! of it ships, so it is never written by the factory and never merged on
//! an upgrade, and it is switched off with that sheet (`mw part css off`,
//! and the client's `?nocss` for one window). A picture or a sheet missing,
//! or one that cannot be read, leaves the usual mark.
//!
//! Nothing in it runs and nothing in it leaves the machine: both are
//! written again from what was read (`cleaned`), keeping only what draws
//! and moves by itself, and what they name by a path from where they are
//! (a picture, a font of the application project) is put in the page
//! itself as a `data:` address, since the page is served before anybody
//! is known (a file of the daemon's would ask who reads it). What they
//! name elsewhere is left out. Whoever opens the page sees it, signed in
//! or not: it is no place for anything private.
//!
//! Beside them, `start/booting.txt` says the lines the screen says under the
//! mark, one at a time (`kernel::booting`, card 1310). Unlike the picture and
//! its sheet they ship: the workspace is given them as a part of the start
//! folder, carried across an upgrade by the three-way merge as the start
//! screen is (`catalog`), and where the factory has no file of them (no
//! application project, or the file taken away) the lines that ship are
//! said. An empty file says none; a file still marked by a merge says the
//! lines that ship until it is put right. They go with the sheet too: `mw
//! part css off` and `?nocss` leave the usual screen, saying nothing. They
//! are text and nothing else, and anybody who opens the page reads them.
//!
//! A picture is put in the page as it is, so that its sheet reaches inside
//! it and it may wear the theme's colours (`var(--faint)`); but one that
//! moves by its own animations (`<animate>`) is put in as an image of its
//! own (`<img>`, a `data:` address), since a browser begins those in a
//! picture in the page only once the page has loaded, which is once the
//! client's script is in: as late as a loading screen can be. Its own
//! `<style>` and its animations work there from the first frame; the sheet
//! beside it places and sizes it (`#booting > img`).

use base64::Engine;
use serde_json::{Value, json};

use crate::Shaped;
use crate::cleaned::{self, Cleaned};
use crate::sheet::Reached;

/// Where the picture is in the application project.
pub const PICTURE: &str = "start/booting.svg";
/// Where its sheet is.
pub const SHEET: &str = "start/booting.css";
/// The folder both are in, which what they name is read from.
pub const FOLDER: &str = "start";
/// Where the lines the screen says are.
pub const LINES: &str = "start/booting.txt";

/// How long the picture and the sheet may each be.
const LONGEST: usize = 512 * 1024;
/// How much of what they name may be put in the page, all together.
const MOST_NAMED: usize = 1024 * 1024;

/// The loading screen as the page wears it: the picture, written again,
/// where there is one; the sheet, where there is one, as it goes in a
/// `<style>`; and the lines it says, as text, none where it says none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Booting {
    pub picture: Option<String>,
    pub sheet: Option<String>,
    pub lines: Vec<String>,
}

/// One of the two read: what it comes to, or why it is not used.
struct Read {
    there: bool,
    used: Option<String>,
    why: Option<String>,
}

impl Shaped {
    /// The loading screen a page is served with, where the factory has one
    /// of its own and it is on.
    pub fn booting(&self) -> Option<Booting> {
        let (booting, _) = self.booted();
        booting
    }

    /// How the loading screen stands: where its files are, whether each is
    /// there and used, why one there is not, what was left out of them, and
    /// whether it is on (it goes with the factory's own stylesheet).
    pub fn booting_stands(&self) -> Value {
        self.booted().1
    }

    fn booted(&self) -> (Option<Booting>, Value) {
        let on = !self.state().style_off;
        let mut left = Vec::new();
        let mut named = 0usize;
        let mut reach = |said: &str| self.named(said, &mut named);
        let picture = self.read_one(
            PICTURE,
            &mut |text| {
                let made = cleaned::svg(text, &mut reach)?;
                if made.animated {
                    return Ok(Cleaned { text: cleaned::as_image(&made.text), ..made });
                }
                Ok(made)
            },
            &mut left,
        );
        let sheet = self.read_one(
            SHEET,
            &mut |text| {
                cleaned::sheet(text, &mut reach)
                    .map(|made| Cleaned { text: cleaned::in_style(&made.text), ..made })
            },
            &mut left,
        );
        let (lines, standing, why) = self.lines(&mut left);
        let count = lines.len();
        let worn = Booting { picture: picture.used.clone(), sheet: sheet.used.clone(), lines };
        let shown = on && (worn.picture.is_some() || worn.sheet.is_some() || !worn.lines.is_empty());
        let stands = json!({
            "path": PICTURE,
            "sheet": SHEET,
            "project": self.application(),
            "on": on,
            "there": picture.there,
            "sheet_there": sheet.there,
            "used": on && picture.used.is_some(),
            "sheet_used": on && sheet.used.is_some(),
            "why": picture.why,
            // As an image of its own where it moves by its own animations (`cleaned::as_image`): its sheet places it
            // but does not reach inside it.
            "drawn": picture.used.as_deref().map(|used| if used.starts_with("<img") { "image" } else { "inline" }),
            "sheet_why": sheet.why,
            "lines": {
                "path": LINES,
                // As it ships where there is no file of the factory's own or it says what ships; refused where a
                // merge still marks it.
                "standing": standing,
                "count": count,
                "shown": on && count > 0,
                "why": why,
            },
            "left": left,
        });
        (shown.then_some(worn), stands)
    }

    /// The lines the screen says, how they stand (`shipped`, `own` or
    /// `refused`) and why where they are refused, what was left out of them
    /// added to `left`.
    fn lines(&self, left: &mut Vec<String>) -> (Vec<String>, &'static str, Option<String>) {
        let Some(text) = self.file(LINES) else { return (kernel::booting::shipped(), "shipped", None) };
        if crate::merged::has_conflicts(&text) {
            let why = format!(
                "it still marks a place both it and the new version changed (`{}`), so the lines that ship are said \
                 until that is put right",
                crate::merged::MINE
            );
            return (kernel::booting::shipped(), "refused", Some(why));
        }
        let read = kernel::booting::read(&text);
        left.extend(read.left.into_iter().map(|said| format!("{LINES}: {said}")));
        (read.lines, if text == kernel::booting::SHIPPED { "shipped" } else { "own" }, None)
    }

    /// One of the two files, read and cleaned by `clean`, what it leaves out
    /// added to `left`.
    fn read_one(
        &self,
        path: &str,
        clean: &mut impl FnMut(&str) -> Result<Cleaned, String>,
        left: &mut Vec<String>,
    ) -> Read {
        let Some(folder) = self.folder() else { return Read { there: false, used: None, why: None } };
        let file = folder.join(path);
        let Ok(bytes) = std::fs::read(&file) else {
            let there = file.exists();
            let why = there.then(|| "it cannot be read, so the usual mark is shown".to_string());
            return Read { there, used: None, why };
        };
        if bytes.len() > LONGEST {
            let why = format!(
                "it is {} KB, and a loading screen's file is {} KB at most, so the usual mark is shown",
                bytes.len() / 1024,
                LONGEST / 1024
            );
            return Read { there: true, used: None, why: Some(why) };
        }
        let Ok(text) = String::from_utf8(bytes) else {
            let why = "it is not text in UTF-8, so the usual mark is shown".to_string();
            return Read { there: true, used: None, why: Some(why) };
        };
        match clean(&text) {
            Ok(made) => {
                for said in made.left {
                    let said = format!("{path}: {said}");
                    if !left.contains(&said) {
                        left.push(said);
                    }
                }
                Read { there: true, used: Some(made.text), why: None }
            }
            Err(why) => Read { there: true, used: None, why: Some(format!("{why}, so it is not used")) },
        }
    }

    /// What an address the picture or its sheet names comes to: a place in
    /// the picture and a `data:` address as they are; a picture or a font of
    /// the application project, by a path from where they are, put in the
    /// page as a `data:` address while what is put there stays under
    /// `MOST_NAMED`; anything else left out.
    fn named(&self, said: &str, named: &mut usize) -> Reached {
        let said = said.trim();
        if said.starts_with('#') || said.get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:")) {
            return Reached::Kept;
        }
        let Some(path) = crate::sheet::file_named(said, FOLDER) else { return Reached::Gone };
        let Some((bytes, kind)) = self.sheet_file(&path) else { return Reached::Gone };
        if *named + bytes.len() > MOST_NAMED {
            return Reached::Gone;
        }
        *named += bytes.len();
        let fragment = said.split_once('#').map(|(_, fragment)| format!("#{fragment}")).unwrap_or_default();
        let base64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        Reached::At(format!("data:{kind};base64,{base64}{fragment}"))
    }
}
