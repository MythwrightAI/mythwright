use ran::tested::{HIDDEN_LINE, Tested, counted, hidden, joined, name_ok};

#[test]
fn hidden_tests_are_written_after_the_block_as_one_program() {
    assert_eq!(
        joined("def rate(d):\n    return 2 * d\n\n\n", "assert rate(2) == 4\n"),
        "def rate(d):\n    return 2 * d\n\nassert rate(2) == 4\n"
    );
}

#[test]
fn a_line_of_what_a_run_printed_that_shows_a_line_of_the_tests_is_said_as_hidden_and_the_message_is_kept() {
    let tests = "x = rate(2)\nassert x == 4, f'rate(2) should be 4, not {x}'\n";
    let errors = "Traceback (most recent call last):\n  File \"/work/main.py\", line 5, in <module>\n    assert x == 4, f'rate(2) should be 4, not {x}'\n           ^^^^^^\nAssertionError: rate(2) should be 4, not 0\n";
    let shown = hidden(errors, tests);
    assert!(!shown.contains("assert x == 4"), "{shown}");
    assert!(shown.contains(&format!("    {HIDDEN_LINE}\n")), "{shown}");
    assert!(shown.ends_with("AssertionError: rate(2) should be 4, not 0\n"), "{shown}");
    // A compiler quotes a line among its own words: still hidden, where it is long enough to be the test's.
    let built = "main.c:9:5: error: too few arguments\n    9 |     assert(rate(2, 3) == 5);\n";
    assert!(!hidden(built, "    assert(rate(2, 3) == 5);\n").contains("rate(2, 3)"));
    // A short line of the tests hides only a line that is just it.
    assert_eq!(hidden("x\n}\nfix this\n", "}\nfix"), "x\n}\nfix this\n");
}

#[test]
fn tests_that_print_a_line_each_are_counted_one_by_one_and_a_failure_says_its_words() {
    let output =
        "1..3\nok 1 - rate(1)\nnot ok 2 - rate(2) should be 4, not 0\nok 3 - rate(0)\nokay, not a test\n";
    let tested = counted("rate", output, "", false);
    assert_eq!(
        tested,
        Tested {
            name: "rate".into(),
            passed: 2,
            total: 3,
            failed: vec!["rate(2) should be 4, not 0".into()]
        }
    );
}

#[test]
fn tests_that_stop_before_their_plan_is_done_fail_those_that_did_not_run_with_the_last_error() {
    let tested = counted(
        "rate",
        "1..4\nok - one\nok - two\n",
        "Traceback\nZeroDivisionError: division by zero\n",
        false,
    );
    assert_eq!((tested.passed, tested.total), (2, 4));
    assert_eq!(tested.failed, ["ZeroDivisionError: division by zero"]);
}

#[test]
fn tests_that_print_no_line_of_their_own_are_one_test_passed_where_the_program_ended_well() {
    assert_eq!(
        counted("rate", "all tests passed\n", "", true),
        Tested { name: "rate".into(), passed: 1, total: 1, failed: vec![] }
    );
    let failed =
        counted("rate", "", &format!("    {HIDDEN_LINE}\nAssertionError: rate(2) should be 4\n\n"), false);
    assert_eq!((failed.passed, failed.total), (0, 1));
    assert_eq!(failed.failed, ["AssertionError: rate(2) should be 4"]);
}

#[test]
fn hidden_tests_are_named_by_letters_digits_dashes_and_underscores() {
    assert!(name_ok("rate") && name_ok("week-2_a"));
    assert!(!name_ok("") && !name_ok("a b") && !name_ok("../x") && !name_ok(&"x".repeat(65)));
}
