//! Whom of a shared channel's listening agents something naming no agent
//! is for (`kernel::shared`).

use kernel::shared::{Listening, heard_by, names};

const STATISTICS: Listening =
    Listening { agent: "statistics-architect-1", project: "statistics", called: "Statistics" };
const PHYSICS: Listening = Listening { agent: "physics-architect-1", project: "physics", called: "Physics" };
const SYSTEMS: Listening =
    Listening { agent: "systems-design-architect-1", project: "systems-design", called: "Systems design" };
const SYSTEMS_TOO: Listening =
    Listening { agent: "systems-design-architect-2", project: "systems-design", called: "Systems design" };

#[test]
fn one_listening_hears_what_names_nobody_and_of_several_only_the_one_whose_project_is_named_alone() {
    let three = [STATISTICS, PHYSICS, SYSTEMS];
    let cases: &[(&str, &[Listening], Option<&str>)] = &[
        // One listens: it, whatever is said.
        ("What should I read next?", &[PHYSICS], Some("physics-architect-1")),
        ("statistics: what is a p-value?", &[PHYSICS], Some("physics-architect-1")),
        // Several: the one of the project named, by its id or by what it is called.
        ("statistics: what is a p-value?", &three, Some("statistics-architect-1")),
        ("For #physics, plan the chapter on optics", &three, Some("physics-architect-1")),
        ("In PHYSICS, what comes after optics?", &three, Some("physics-architect-1")),
        ("A plan for systems design, please", &three, Some("systems-design-architect-1")),
        ("Plan the next systems-design topic.", &three, Some("systems-design-architect-1")),
        // Naming none, or two, is for nobody.
        ("What should I read next?", &three, None),
        ("How do physics and statistics meet?", &three, None),
        // A piece of a word is no name.
        ("Some metaphysics, then", &three, None),
        ("statistical thinking", &three, None),
        // A project two of them are of names no one of them.
        ("systems design: what next?", &[STATISTICS, SYSTEMS, SYSTEMS_TOO], None),
        // Nobody listens: nobody.
        ("statistics", &[], None),
    ];
    for (said, listening, wanted) in cases {
        let names: Vec<&str> = listening.iter().map(|one| one.agent).collect();
        assert_eq!(heard_by(said, listening), *wanted, "{said:?} among {names:?}");
    }
}

#[test]
fn a_word_is_named_where_it_stands_alone_whatever_its_case() {
    let cases: &[(&str, &str, bool)] = &[
        ("statistics", "statistics", true),
        ("Statistics.", "statistics", true),
        ("(#statistics)", "statistics", true),
        ("gpu-programming: shaders", "gpu-programming", true),
        ("gpu-programming-2", "gpu-programming", false),
        ("my-statistics", "statistics", false),
        ("statistics_notes", "statistics", false),
        ("Ça, physique", "physique", true),
        ("anything", "", false),
        ("anything", "  ", false),
    ];
    for (said, word, wanted) in cases {
        assert_eq!(names(said, word), *wanted, "{said:?} names {word:?}");
    }
}
