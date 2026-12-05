//! How many tests passed and failed, read from what each common runner prints (`hosting::tested`).

use hosting::tested::{Tested, counted};

fn both(passed: u64, failed: u64) -> Option<Tested> {
    Some(Tested { passed, failed })
}

#[test]
fn what_each_common_runner_prints_is_read_as_how_many_passed_and_failed() {
    let cases: &[(&str, &str, Option<Tested>)] = &[
        (
            "cargo, a line for each test program, summed",
            "running 3 tests\ntest result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
             running 2 tests\ntest result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n",
            both(4, 1),
        ),
        (
            "cargo in colour",
            "test result: \u{1b}[32mok\u{1b}[0m. 7 passed; 0 failed; 0 ignored\n",
            both(7, 0),
        ),
        (
            "Go's -v, a subtest not counted beside its test",
            "=== RUN   TestA\n--- PASS: TestA (0.00s)\n=== RUN   TestB\n    --- PASS: TestB/one (0.00s)\n\
             --- FAIL: TestB (0.01s)\nFAIL\n",
            both(1, 1),
        ),
        (
            "pytest's last line",
            "tests/a.py ..F\n===== 1 failed, 2 passed, 1 warning in 0.12s =====\n",
            both(2, 1),
        ),
        (
            "pytest, all passed",
            "======================== 5 passed in 0.10s ========================\n",
            both(5, 0),
        ),
        ("Node's runner", "# tests 6\n# suites 0\n# pass 5\n# fail 1\n# cancelled 0\n", both(5, 1)),
        ("Node's runner in its newer words", "ℹ tests 9\nℹ pass 9\nℹ fail 0\n", both(9, 0)),
        ("Jest", "Test Suites: 1 failed, 1 total\nTests:       1 failed, 4 passed, 5 total\n", both(4, 1)),
        ("Vitest", " Test Files  2 passed (2)\n      Tests  1 failed | 3 passed (4)\n", both(3, 1)),
        (
            "cargo taken over Go where both are seen",
            "--- PASS: TestA\ntest result: ok. 2 passed; 0 failed\n",
            both(2, 0),
        ),
        ("a build, which says no count", "   Compiling shop v0.1.0\n    Finished dev [unoptimized]\n", None),
        ("a line that only mentions passing", "everything passed review in 3 days\n", None),
    ];
    for (what, output, expected) in cases {
        assert_eq!(counted(output), *expected, "{what}");
    }
}
