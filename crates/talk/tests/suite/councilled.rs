//! What a council was asked about (`talk::councilled`): the branch, the
//! commit or the card named in what was asked, as a table of cases.

use talk::councilled::about;

#[test]
fn what_a_council_was_asked_about_is_the_branch_the_commit_or_the_card_it_names_in_that_order() {
    let cases: &[(&str, &str)] = &[
        ("@review review this change: the branch shop-12", "branch shop-12"),
        ("@review look at branch `feature/cart-total`.", "branch feature/cart-total"),
        ("@review is Branch shop-12 ready? and commit 1a2b3c4d", "branch shop-12"),
        ("@review look at commit 1A2B3C4", "commit 1a2b3c4"),
        ("@review what of 9f8e7d6c5b4a?", "commit 9f8e7d6c5b4a"),
        ("@review is commit deadbeef right?", "commit deadbeef"),
        ("@review look at shop-12", "card shop-12"),
        ("@review is SHOP-7 done, or shop-12?", "card shop-7"),
        // Nothing named: words of hexadecimal letters alone, a number alone, another project's card, a bare name.
        ("@review deadbeef facade", ""),
        ("@review 12345678 lines", ""),
        ("@review look at cafe-12 and shopping-3", ""),
        ("@review branch", ""),
        ("@review what do you think?", ""),
    ];
    for (asked, said) in cases {
        let found = about(asked, Some("shop")).map(|one| one.said()).unwrap_or_default();
        assert_eq!(found, *said, "{asked}");
    }
    assert_eq!(about("@review look at shop-12", None), None, "a card is known by its project");
}
