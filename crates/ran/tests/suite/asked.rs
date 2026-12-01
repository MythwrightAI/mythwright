use ran::asked::{Ask, Asking, Before, before, theirs};

fn walled() -> Asking {
    Asking { walled: true, ..Asking::default() }
}

#[test]
fn a_person_is_asked_where_it_runs_first_then_for_the_gpu_then_whose_it_is_each_until_they_allowed_it() {
    let all = Asking { walled: false, gpu: true, theirs: true, ..Asking::default() };
    assert_eq!(before(all), Before::Ask(Ask::Open));
    assert_eq!(before(Asking { allowed_open: true, ..all }), Before::Ask(Ask::Gpu));
    assert_eq!(before(Asking { allowed_open: true, allowed_gpu: true, ..all }), Before::Ask(Ask::Theirs));
    assert_eq!(
        before(Asking { allowed_open: true, allowed_gpu: true, allowed_theirs: true, ..all }),
        Before::Run
    );
    // Behind a wall, a block of one's own on no GPU is asked nothing.
    assert_eq!(before(walled()), Before::Run);
    assert_eq!(before(Asking { theirs: true, ..walled() }), Before::Ask(Ask::Theirs));
}

#[test]
fn an_agent_is_asked_nothing_and_is_refused_where_a_person_would_be_asked_about_the_wall_or_the_gpu() {
    let agent = Asking { agent: true, ..walled() };
    assert_eq!(before(Asking { theirs: true, ..agent }), Before::Run);
    assert!(matches!(before(Asking { gpu: true, ..agent }), Before::Refuse(said) if said.contains("GPU")));
    assert!(
        matches!(before(Asking { walled: false, ..agent }), Before::Refuse(said) if said.contains("No wall"))
    );
}

#[test]
fn a_page_is_somebody_elses_where_anybody_else_or_nobody_known_wrote_on_it() {
    let ada = Some("user:ada".to_string());
    assert!(!theirs("user:ada", Some(&[ada.clone(), ada.clone()])));
    assert!(theirs("user:ada", Some(&[ada.clone(), Some("agent:writer".into())])));
    assert!(theirs("user:ada", Some(&[ada, None])));
    assert!(theirs("user:ada", None));
}

#[test]
fn what_is_asked_is_answered_by_a_word_and_says_it_is_asked_once() {
    for ask in [Ask::Open, Ask::Gpu, Ask::Theirs] {
        assert!(ask.said("none here").contains("asked once"), "{ask:?}");
    }
    assert_eq!([Ask::Open.word(), Ask::Gpu.word(), Ask::Theirs.word()], ["open", "gpu", "theirs"]);
    assert!(
        Ask::Open
            .said("this factory was started holding no walls")
            .contains("(this factory was started holding no walls)")
    );
}
