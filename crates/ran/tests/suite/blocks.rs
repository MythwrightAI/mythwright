use ran::blocks::{Fenced, fenced, nth};

fn block(language: &str, code: &str) -> Fenced {
    Fenced { language: language.into(), code: code.into(), tests: None }
}

#[test]
fn a_pages_blocks_are_those_that_name_their_language_in_order_and_one_that_names_none_moves_no_other() {
    let page = "# A page\n\n```python\nprint(1)\n```\n\nWords.\n\n```\nno language\n```\n\n    indented, no language\n\n~~~ C extra\nint main() {}\n\n~~~\n";
    assert_eq!(fenced(page), [block("python", "print(1)"), block("c", "int main() {}\n")]);
    assert_eq!(nth(page, 1), Some(block("c", "int main() {}\n")));
    assert_eq!(nth(page, 2), None);
}

#[test]
fn a_fence_is_closed_only_by_as_many_of_its_own_marks_and_a_block_left_open_runs_to_the_end() {
    let page = "````md\n```\nstill in\n````\n```js\nconsole.log(1)\n";
    assert_eq!(fenced(page), [block("md", "```\nstill in"), block("js", "console.log(1)")]);
}

#[test]
fn a_block_in_a_list_is_taken_in_as_far_as_its_fence_is_and_no_further() {
    let page = "- a step\n\n  ```sh\n  echo one\n    echo two\n  ```\n";
    assert_eq!(fenced(page), [block("sh", "echo one\n  echo two")]);
}

#[test]
fn a_line_of_code_spans_is_no_fence() {
    assert!(fenced("```a``` and ```b```\n").is_empty());
}

#[test]
fn a_block_in_a_quotation_is_a_block_of_the_page_as_any_other_is() {
    let page = "> Said:\n>\n> ```python\n> print(1)\n> ```\n\n```sh\n> not a quotation\n```\n";
    assert_eq!(fenced(page), [block("python", "print(1)"), block("sh", "> not a quotation")]);
}

#[test]
fn a_fence_names_its_hidden_tests_by_a_word_after_its_language_and_a_name_that_cannot_be_one_names_none() {
    let page = "```python tests=rate\ndef rate(d):\n    return 0\n```\n\n```c extra tests=two_words-ok\nint x;\n```\n\n```python tests=no/slashes\npass\n```\n";
    let found: Vec<Option<String>> = fenced(page).into_iter().map(|block| block.tests).collect();
    assert_eq!(found, [Some("rate".to_string()), Some("two_words-ok".to_string()), None]);
    assert_eq!(nth(page, 0).unwrap().language, "python");
}
