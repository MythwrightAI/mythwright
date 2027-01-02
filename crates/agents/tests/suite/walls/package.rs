//! What a package can ask to have behind the wall.

use agents::Extension;

use super::MANIFEST;

#[test]
fn a_package_says_what_its_program_needs_behind_a_wall_and_is_told_what_is_wrong_with_how_it_said_it() {
    let said = Extension::load(&MANIFEST.replace("PROGRAM", "standin")).unwrap();
    assert_eq!(said.wall.beside, [".."]);
    assert_eq!(said.wall.keeps, [".standin", ".standin.json"]);
    // One that says nothing needs nothing more than any program does.
    let plain = MANIFEST.replace("PROGRAM", "standin");
    let plain = plain.split("  wall:").next().unwrap();
    assert_eq!(Extension::load(plain).unwrap().wall, Default::default());

    let wrong = |wall: &str| -> String {
        let manifest = format!("{plain}  wall:\n{wall}");
        Extension::load(&manifest).err().expect("a manifest that is wrong").join("; ")
    };
    let said = wrong("    keeps: [\"/etc\"]\n");
    assert!(
        said.contains("agent.wall.keeps")
            && said.contains("`/etc` is not a folder or file written from the home"),
        "{said}"
    );
    let said = wrong("    keeps: [\"../elsewhere\"]\n");
    assert!(said.contains("`../elsewhere` is not"), "{said}");
    let said = wrong("    beside: [\"/usr\"]\n");
    assert!(
        said.contains("agent.wall.beside") && said.contains("written from where the program's file is"),
        "{said}"
    );
    let said = wrong("    keeps: .standin\n");
    assert!(said.contains("agent.wall.keeps") && said.contains("must be a list"), "{said}");
    let said = wrong("    shows: [\".standin\"]\n");
    let there = "beside, keeps, signin, reads, its_own, empties, empty, instructions";
    assert!(said.contains(&format!("has no `shows`; there are: {there}")), "{said}");

    // Which of what it keeps is its sign-in: one of them, or within one.
    let told = format!("{plain}  wall:\n    keeps: [\".standin\", \".standin.json\"]\n");
    let within = format!("{told}    signin: [\".standin/auth\", \".standin.json\"]\n");
    assert_eq!(Extension::load(&within).unwrap().wall.signin, [".standin/auth", ".standin.json"]);
    assert!(Extension::load(&told).unwrap().wall.signin.is_empty(), "one that says none has none");
    let said = wrong("    keeps: [\".standin\"]\n    signin: [\".elsewhere/auth\", \".standin-two\"]\n");
    assert!(
        said.contains("agent.wall.signin") && said.contains("`.elsewhere/auth` is not one of `keeps`"),
        "{said}"
    );
    assert!(
        said.contains("`.standin-two` is not one of `keeps`"),
        "a name that only begins as one does: {said}"
    );
    let said = wrong("    keeps: [\".standin\"]\n    signin: [\".standin/../.ssh\"]\n");
    assert!(
        said.contains("agent.wall.signin") && said.contains("`.standin/../.ssh` is not a folder or file"),
        "{said}"
    );
    let said = wrong("    keeps: [\".standin\"]\n    signin: [\"/etc/passwd\"]\n");
    assert!(
        said.contains("agent.wall.signin") && said.contains("`/etc/passwd` is not a folder or file"),
        "{said}"
    );

    // The file its program reads as its standing instructions: one,
    // written from the home, and none of its sign-in.
    let named = format!("{told}    instructions: \".standin/brief.md\"\n");
    assert_eq!(Extension::load(&named).unwrap().wall.instructions.as_deref(), Some(".standin/brief.md"));
    assert_eq!(Extension::load(&told).unwrap().wall.instructions, None, "one that says none has none");
    for wrongly in ["\"/etc/motd\"", "\"../brief.md\"", "\"\"", "[\".standin/brief.md\"]"] {
        let said = wrong(&format!("    keeps: [\".standin\"]\n    instructions: {wrongly}\n"));
        assert!(
            said.contains("agent.wall.instructions") && said.contains("is not a file written from the home"),
            "{wrongly}: {said}"
        );
    }
    let said = wrong(
        "    keeps: [\".standin\"]\n    signin: [\".standin/auth\"]\n    instructions: \".standin/auth/brief.md\"\n",
    );
    assert!(said.contains("agent.wall.instructions") && said.contains("is of the sign-in"), "{said}");
}
