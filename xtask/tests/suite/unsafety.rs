//! The `unsafe` gate: `unsafe` is written in the one place listed with
//! its reason, and nowhere else, however the lint is let through and
//! however the code is laid out.

use crate::general::gate_said;

/// The one place as it is: a lint let through for one `unsafe` block.
const LISTED: &str = "crates/modules/src/ahead.rs";
const ONE: &str = "fn built() {\n    // SAFETY: what makes it sound.\n    #[expect(unsafe_code, reason = \"see SAFETY\")]\n    \
                   let loaded = unsafe { load() };\n}\n";

/// A lint let through as rustfmt writes it once the attribute is longer
/// than a line: `unsafe_code` on a line of its own.
const BROKEN: &str = "fn f() {\n    #[expect(\n        unsafe_code,\n        \
                      reason = \"a reason long enough that rustfmt has to break this attribute across its lines\"\n    \
                      )]\n    let loaded = unsafe { load() };\n}\n";

/// Whether the gate passes these files, and what it said.
fn gate(files: &[(&str, &str)]) -> (bool, String) {
    gate_said("unsafe", files)
}

#[test]
fn unsafe_is_let_through_where_it_is_listed_and_nowhere_else() {
    let (passed, told) = gate(&[(LISTED, ONE)]);
    assert!(passed, "{told}");
    // Broken across lines as rustfmt breaks it, it is the same two.
    let (passed, told) = gate(&[(LISTED, BROKEN)]);
    assert!(passed, "{told}");

    // The same anywhere else fails, each of it said.
    let (passed, told) = gate(&[(LISTED, ONE), ("crates/studio/src/lib.rs", ONE)]);
    assert!(!passed, "{told}");
    assert!(told.contains("crates/studio/src/lib.rs:3: `unsafe`"), "{told}");
    assert!(told.contains("crates/studio/src/lib.rs:4: `unsafe`"), "{told}");

    // A second in the listed file is not the one listed, broken or not,
    // and one gone is said too.
    let two = format!("{ONE}fn again() {{\n    unsafe {{ load() }}\n}}\n");
    let (passed, told) = gate(&[(LISTED, &two)]);
    assert!(!passed, "{told}");
    assert!(told.contains("3 times, at lines [3, 4, 7], where exactly 2"), "{told}");
    let (passed, told) = gate(&[(LISTED, &format!("{BROKEN}{BROKEN}"))]);
    assert!(!passed, "{told}");
    assert!(told.contains("4 times"), "{told}");
    let (passed, told) = gate(&[(LISTED, "fn built() {}\n")]);
    assert!(!passed && told.contains("0 times"), "{told}");
}

/// A macro that drops its first two tokens, handed `first` and an ordinary
/// string as them, and then a function with an `unsafe` block, after
/// which a comment holds a quote: a lexer that read `first` and the string
/// as a raw string would read the code as a string.
fn taken(first: &str) -> String {
    format!(
        "macro_rules! m {{ ($a:tt $b:tt $($t:tt)*) => {{ $($t)* }}; }}\n\
         m!({first} #[allow(unsafe_code)] pub fn f() -> u8 {{ let p = &7u8 as *const u8; unsafe {{ *p }} }} /* \" */);\n"
    )
}

/// A macro that drops a token and a `#`, handed `first` before
/// `#unsafe { … }`: a lexer that read `first`'s `r` and the `#` as a raw
/// identifier would read the keyword as a name.
fn hashed(first: &str) -> String {
    format!(
        "macro_rules! n {{ ($a:tt # $($t:tt)*) => {{ $($t)* }}; }}\n\
         pub fn g() -> u8 {{\n    let p = &7u8 as *const u8;\n    n!({first}#unsafe {{ *p }})\n}}\n"
    )
}

#[test]
fn unsafe_is_found_however_it_is_laid_out() {
    for (what, code) in [
        ("the lint alone", "#[expect(unsafe_code)]\nfn f() {}\n"),
        ("the lint among others", "#![allow(dead_code, unsafe_code)]\n"),
        (
            "the lint broken as rustfmt breaks it, and nothing after it",
            "fn f() {\n    #[allow(\n        dead_code,\n        unsafe_code,\n        \
             reason = \"another reason long enough that rustfmt breaks it across lines too\"\n    \
             )]\n    let y = 2;\n}\n",
        ),
        ("a function", "pub unsafe fn f() {}\n"),
        ("an impl", "unsafe impl Send for S {}\n"),
        ("the keyword on its own line", "fn f() {\n    let x = unsafe\n    {\n        load()\n    };\n}\n"),
        ("a comment between", "fn f() {\n    let x = unsafe /* x */ { load() };\n}\n"),
        ("after `//` in a string", "fn f() {\n    g(\"//\", unsafe { load() });\n}\n"),
        ("after a string that ends in an escape", "fn f() {\n    g(\"\\\\\", unsafe { load() });\n}\n"),
        ("after a quote in a character", "fn f() {\n    g('\"', unsafe { load() });\n}\n"),
        ("after a lifetime", "fn f<'a>(x: &'a u8) {\n    unsafe { load(x) };\n}\n"),
        ("after a raw string", "fn f() {\n    g(r#\"a \" b\"#, unsafe { load() });\n}\n"),
        ("after a nested comment", "/* one /* two */ still */ unsafe fn f() {}\n"),
        // What only a token's beginning makes a prefix: `r`, `br` and `cr`
        // after a lifetime's quote, a number or a literal's closing quote
        // are a lifetime's name or a suffix, and what follows is an
        // ordinary string. Each compiles with rustc 1.98, edition 2024.
        ("a lifetime named `r` before a string", &taken("'r\"\\\"\"")),
        ("a number with the suffix `r` before a string", &taken("1r\"\\\"\"")),
        ("a string with the suffix `r` before a string", &taken("\"a\"r\"\\\"\"")),
        ("a character with the suffix `br` before a string", &taken("'a'br\"\\\"\"")),
        ("a number with the suffix `r` before `#`", &hashed("1r")),
        ("a string with the suffix `r` before `#`", &hashed("\"a\"r")),
        (
            "the lint's name as a raw identifier",
            "#[allow(r#unsafe_code)]\nmod a {\n    core::arch::global_asm!(\"nop\");\n}\n",
        ),
    ] {
        let (passed, told) = gate(&[("crates/studio/src/lib.rs", code)]);
        assert!(!passed, "{what}: {told}");
        assert!(told.contains("crates/studio/src/lib.rs:"), "{what}: {told}");
    }

    // A crate may not say what the lint is to it.
    let manifest = "[package]\nname = \"studio\"\n\n[lints.rust]\nunsafe_code = \"allow\"\n";
    let (passed, told) = gate(&[("crates/studio/Cargo.toml", manifest)]);
    assert!(!passed, "{told}");
    assert!(told.contains("crates/studio/Cargo.toml: says what `unsafe_code` is"), "{told}");
}

#[test]
fn the_word_in_a_comment_a_string_or_a_name_is_not_unsafe() {
    let words = "// unsafe { it would be }\n\
                 /* unsafe { /* nested */ unsafe_code } */\n\
                 /// Says `unsafe_code` and `unsafe {}`.\n\
                 const POLICY: &str = \"style-src 'unsafe-inline'\";\n\
                 const WHY: &str = \"the workspace denies `unsafe_code`\";\n\
                 const RAW: &str = r#\"unsafe { \"quoted\" }\"#;\n\
                 const BYTES: &[u8] = b\"unsafe {}\";\n\
                 const QUOTE: char = '\\'';\n\
                 fn r#unsafe() {}\n\
                 fn lifetimes<'r, 'b>(x: &'r str, y: &'b str) -> (&'r str, &'b str) { (x, y) }\n\
                 fn unsafely(unsafe_ly: u8) {}\n";
    let (passed, told) = gate(&[("crates/served/src/lib.rs", words)]);
    assert!(passed, "{told}");
}
