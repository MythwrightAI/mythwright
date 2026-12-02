//! A card's merge message and branch, said by its stage's row as a
//! template (`deciding::templated`).

use deciding::templated::{BRANCH, MESSAGE, branch, filled};

#[test]
fn a_template_is_filled_with_the_cards_id_and_title_and_one_that_names_anything_else_is_the_default() {
    let cases = [
        (MESSAGE, "shop-1: Add a cart"),
        ("${title} (${item})", "Add a cart (shop-1)"),
        ("Land ${item}", "Land shop-1"),
        // A blank nothing is handed for, or one that works something out.
        ("${who} did ${item}", "shop-1: Add a cart"),
    ];
    for (template, said) in cases {
        assert_eq!(filled(template, MESSAGE, "shop-1", "Add a cart"), said, "{template}");
    }
}

#[test]
fn a_branch_is_named_by_its_template_with_the_title_made_fit_and_nothing_where_it_says_what_was_always_said()
{
    let cases = [
        ("", None),
        (BRANCH, None),
        ("lane/${item}", None),
        ("feature/${item}", Some("feature/shop-1")),
        ("feature/${item}-${title}", Some("feature/shop-1-add-a-cart")),
        ("${nope}", None),
    ];
    for (template, named) in cases {
        assert_eq!(branch(template, "shop-1", "Add a cart!").as_deref(), named, "{template}");
    }
}
