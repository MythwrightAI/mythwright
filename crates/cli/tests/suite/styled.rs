//! The factory's own stylesheet's switch from the terminal (`part css`):
//! how it stands, off for every page, and on again.

use serde_json::Value;

use crate::Rig;

#[tokio::test]
async fn the_factorys_own_stylesheet_is_switched_off_and_on_again_from_the_terminal() {
    let rig = Rig::signed_in().await;
    let stands = rig.run(&["part", "css"]).await.ok();
    assert_eq!(
        stands.trim_end(),
        format!(
            "this factory has no application project to hold styles/custom.css; switched on: every page wears it \
             (`{} part css off` takes it off)",
            brand::CLI
        )
    );
    let off = rig.run(&["part", "css", "off"]).await.ok();
    assert!(
        off.contains(&format!("switched off: no page wears it (`{} part css on` puts it back)", brand::CLI)),
        "{off}"
    );
    let read: Value = serde_json::from_str(&rig.run(&["part", "css", "--json"]).await.ok()).unwrap();
    assert_eq!(
        (&read["path"], &read["on"], &read["there"]),
        (&"styles/custom.css".into(), &false.into(), &false.into())
    );
    // Said twice, it stays as it is.
    assert!(rig.run(&["part", "css", "off"]).await.ok().contains("switched off"));
    assert!(rig.run(&["part", "css", "on"]).await.ok().contains("switched on: every page wears it"));

    let wrong = rig.run(&["part", "css", "maybe"]).await;
    assert_ne!(wrong.code, 0);
    assert!(wrong.err.contains("`maybe` is not something"), "{}", wrong.err);
}
