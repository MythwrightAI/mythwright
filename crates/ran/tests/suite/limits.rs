use extensions::runners::Limits;
use ran::limited::{Ended, Held, holding};

#[test]
fn a_step_is_held_by_the_systems_own_limits_in_the_shells_own_units_before_it_becomes_its_program() {
    let said = holding(&Held { seconds: 10, memory: 2048, files: 256, output: 65536 });
    if cfg!(windows) {
        assert!(said.is_empty(), "no shell holds a limit there");
        return;
    }
    assert_eq!(said[..2], ["/bin/sh".to_string(), "-c".into()]);
    assert_eq!(said[3], "sh");
    let script = &said[2];
    // Kilobytes it may write to, blocks of 512 bytes a file may grow to, and the processor's time a second past its own.
    for limit in ["ulimit -d 2097152", "ulimit -f 524288", "ulimit -t 11"] {
        assert!(script.contains(limit), "{script}");
    }
    // Held, or nothing runs; then it becomes the step's program, its words passed as they are.
    assert!(script.contains("exit 125"), "{script}");
    assert!(script.ends_with("exec \"$@\""), "{script}");
}

#[test]
fn a_run_stopped_by_its_time_or_by_a_limit_the_system_holds_says_which_in_a_sentence_and_one_that_ended_says_nothing()
 {
    let limits = Limits { seconds: 3, files: 8, ..Limits::default() };
    let timed_out = Ended { timed_out: true, signal: Some(9), ..Ended::default() };
    assert_eq!(
        ran::stopped(&timed_out, &limits).unwrap(),
        "Stopped after 3 seconds: that is the most a block may run here, as the package that runs it says \
         (`limits.seconds`), or less where the run asked for less."
    );
    let processor = Ended { signal: Some(24), ..Ended::default() };
    assert_eq!(
        ran::stopped(&processor, &limits).unwrap(),
        "Stopped when it had used 4 seconds of the processor."
    );
    let file = Ended { signal: Some(25), ..Ended::default() };
    assert_eq!(ran::stopped(&file, &limits).unwrap(), "Stopped as a file it wrote grew past 8 megabytes.");
    assert_eq!(ran::stopped(&Ended { exit: Some(1), ..Ended::default() }, &limits), None);
}
