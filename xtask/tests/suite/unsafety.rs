//! The `unsafe` gate: `unsafe` is written in the one place listed with
//! its reason, and nowhere else, however the lint is let through.

use crate::general::gate_said;

/// The one place as it is: a lint let through for one `unsafe` block.
const LISTED: &str = "crates/modules/src/ahead.rs";
const ONE: &str = "fn built() {\n    // SAFETY: what makes it sound.\n    #[expect(unsafe_code, reason = \"see SAFETY\")]\n    \
                   let loaded = unsafe { load() };\n}\n";

#[test]
fn unsafe_is_let_through_where_it_is_listed_and_nowhere_else() {
    let (passed, told) = gate_said("unsafe", &[(LISTED, ONE)]);
    assert!(passed, "{told}");

    // The same anywhere else fails, each line of it said.
    let (passed, told) = gate_said("unsafe", &[(LISTED, ONE), ("crates/studio/src/lib.rs", ONE)]);
    assert!(!passed, "{told}");
    assert!(told.contains("crates/studio/src/lib.rs:3: `unsafe`"), "{told}");
    assert!(told.contains("crates/studio/src/lib.rs:4: `unsafe`"), "{told}");

    // So does the lint let through alone, or by `allow`, or an `unsafe fn` or `impl`.
    for code in [
        "#[expect(unsafe_code)]\nfn f() {}\n",
        "#![allow(dead_code, unsafe_code)]\n",
        "pub unsafe fn f() {}\n",
        "unsafe impl Send for S {}\n",
    ] {
        let (passed, told) = gate_said("unsafe", &[("crates/studio/src/lib.rs", code)]);
        assert!(!passed, "{code}: {told}");
    }

    // A second in the listed file is not the one listed.
    let two = format!("{ONE}fn again() {{ unsafe {{ load() }} }}\n");
    let (passed, told) = gate_said("unsafe", &[(LISTED, &two)]);
    assert!(!passed, "{told}");
    assert!(told.contains("where 2 are let through"), "{told}");

    // A crate may not say what the lint is to it.
    let manifest = "[package]\nname = \"studio\"\n\n[lints.rust]\nunsafe_code = \"allow\"\n";
    let (passed, told) = gate_said("unsafe", &[("crates/studio/Cargo.toml", manifest)]);
    assert!(!passed, "{told}");
    assert!(told.contains("crates/studio/Cargo.toml: says what `unsafe_code` is"), "{told}");

    // The word in a comment or in a page's policy is not code.
    let words = "// unsafe { it would be }\nconst POLICY: &str = \"style-src 'unsafe-inline'\";\n";
    let (passed, told) = gate_said("unsafe", &[("crates/served/src/lib.rs", words)]);
    assert!(passed, "{told}");
}
