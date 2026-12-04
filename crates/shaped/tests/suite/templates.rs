//! An agent template as its file says it (card 870), read by
//! `shaped::templates::read`: each that ships reads and is a part, and what
//! one may not say is refused by name.

use agents::SlotSpec;
use shaped::catalog::{self, Kind};
use shaped::templates::{Place, read};

#[test]
fn every_template_that_ships_reads_is_a_part_and_none_is_where_the_dialog_begins() {
    let all = catalog::shipped(None);
    let names: Vec<&str> = behaviours::TEMPLATES.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["channel-assistant", "helper", "reviewer", "visual-maker", "worker"]);
    for (name, text) in behaviours::TEMPLATES {
        let template = read(name, text).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert!(template.offered && !template.first, "{name}");
        let path = format!("agents/{name}.toml");
        assert!(all.iter().any(|part| part.path == path && part.kind == Kind::Template), "{path}");
    }
    let helper = read("helper", behaviours::TEMPLATES[1].1).unwrap();
    let usual: Vec<String> = kernel::principal::AGENT_SCOPES.iter().map(|scope| scope.to_string()).collect();
    assert_eq!((helper.holds, helper.project), (usual, Place::None), "what a hand-added agent held before");
    let maker = read("visual-maker", behaviours::TEMPLATES[3].1).unwrap();
    assert_eq!((maker.role.as_deref(), maker.works.as_deref()), (Some("tutor"), Some("asked")));
}

#[test]
fn a_template_is_refused_by_the_line_it_may_not_say() {
    let cases = [
        ("title = \"T\"\nwall = \"off\"", "`wall` is not said by a template"),
        ("title = \"T\"\nreads = [\"~/.ssh\"]", "`reads` is not said by a template"),
        ("title = \"T\"\nchanges = [\"/\"]", "`changes` is not said"),
        ("title = \"T\"\noutlives = \"on\"", "`outlives` is not said"),
        ("title = \"T\"\nweb = \"on\"", "`web` is not said"),
        ("title = \"T\"\nsecrets = [\"A=b\"]", "`secrets` is not said"),
        ("title = \"T\"\nsignins = [\"key\"]", "`signins` is not said"),
        ("title = \"T\"\npermission = \"full\"", "`permission = \"full\"` is not said"),
        ("title = \"T\"\nadapter = \"builtin\"", "chosen at the door each time"),
        ("title = \"T\"\nname = \"one\"", "chosen at the door each time"),
        ("title = \"T\"\nholds = [\"shell\"]", "`shell` is never given by a file"),
        ("title = \"T\"\nholds = [\"secrets:use\"]", "`secrets:use` is never given by a file"),
        ("title = \"T\"\nholds = [\"environments:secrets\"]", "`environments:secrets` is never given"),
        ("title = \"T\"\nholds = [\"admin\"]", "`admin` is never given by a file"),
        ("title = \"T\"\nholds = [\"elevated:grant\"]", "never by an agent"),
        ("title = \"T\"\nholds = [\"nonsense\"]", "no scope this factory knows"),
        ("title = \"T\"\ncolour = \"red\"", "`colour` is no key of a template"),
        ("says = \"no title\"", "says no `title`"),
        ("title = \"T\"\nproject = \"elsewhere\"", "`project` is one of `ask`, `none`"),
        ("title = \"T\"\nworks = \"anywhere\"", "`works` is one of `asked`, `own`"),
        ("title = \"T\"\nrole = \"Big Role\"", "cannot be a role"),
        ("title = [", "it is not TOML"),
    ];
    for (text, said) in cases {
        let why = read("t", text).expect_err(text);
        assert!(why.contains(said), "{text}: {why}");
    }
}

#[test]
fn a_template_says_nothing_held_unless_it_names_it_and_goes_under_what_the_door_says() {
    let template = read("t", "title = \"T\"\nproject = \"none\"\nrole = \"tutor\"").unwrap();
    assert!(template.holds.is_empty(), "nothing named, nothing held");
    let (spec, more) = template.under(SlotSpec { name: "maker".into(), ..SlotSpec::default() });
    assert_eq!(spec.scopes, Some(Vec::new()));
    assert_eq!((spec.project.as_deref(), spec.role.as_deref()), (Some(""), Some("tutor")));
    assert_eq!(more["template"], "t");
    let said = SlotSpec {
        name: "maker".into(),
        project: Some("shop".into()),
        role: Some("worker".into()),
        scopes: Some(vec!["board".into()]),
        ..SlotSpec::default()
    };
    let (spec, _) = template.under(said);
    assert_eq!(
        (spec.project.as_deref(), spec.role.as_deref(), spec.scopes),
        (Some("shop"), Some("worker"), Some(vec!["board".to_string()])),
        "what the door says goes over it"
    );
    let asks = read("t", "title = \"T\"\nholds = [\"board:read\"]").unwrap();
    let (spec, _) = asks.under(SlotSpec::default());
    assert_eq!(spec.project, None, "`ask`: the door's project, or none said");
}
