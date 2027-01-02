//! A disk mounted while the factory runs, which the holder of a wall cannot
//! show only to read: the card that meets it is stopped once, with the true
//! reason, and is kept as it is asked again (`hosting::written::never_asked`).
//! No disk is mounted: the holder is one that refuses once a file is beside it.

use hosting::Walls;
use serde_json::json;

use crate::Rig;
use crate::exact::{ask, shop, worked};
use crate::gitted::git;
use crate::linked::tried;
use crate::through::ways_to_hold;

const HOLDER: &str = r#"#!/bin/sh
case " $* " in *'--bind /put/'*' / '*)
  if [ -e "$0.mounted" ]; then
    echo "bwrap: Can't remount readonly on /newroot/mnt/stick: Operation not permitted" >&2
    exit 1
  fi ;;
esac
exec /usr/bin/bwrap "$@"
"#;

#[tokio::test]
async fn a_card_is_stopped_once_by_a_disk_mounted_since_the_start_and_is_kept_as_it_is_asked_again() {
    if ways_to_hold().len() < 2 {
        return;
    }
    let at = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("mountedsince-{}", &kernel::id::secret()[..12]));
    std::fs::create_dir_all(&at).unwrap();
    let holder = at.join("holder");
    crate::program(&holder, HOLDER);
    let walls = Walls::Held(holder);
    assert_eq!(hosting::written::can(&walls), Ok(()));

    let rig = Rig::holding(walls.clone()).await;
    let dir = shop(&rig).await;
    let (lane, _) = worked(&rig, &dir, "shop-1").await;
    let keep = json!({ "item": "shop-1", "dir": ".lanes/shop-1", "by": "worker" });
    std::fs::write(lane.join("one.md"), "one\n").unwrap();
    assert_eq!(ask(&rig, "place.keep", keep.clone()).await["committed"], true);

    std::fs::write(at.join("holder.mounted"), "").unwrap();
    std::fs::write(lane.join("two.md"), "two\n").unwrap();
    let tip = git(&lane, &["rev-parse", "HEAD"]);
    let step = tried(&rig, "place.keep", keep.clone(), async |_| {}).await;
    let why = step.error.unwrap_or_else(|| panic!("it was kept: {}", step.output));
    assert!(why.contains("no longer holds the wall") && why.contains("mounted at `/mnt/stick`"), "{why}");
    assert!(why.contains("Ask again") && !why.contains("another program at work"), "{why}");
    assert_eq!(git(&lane, &["rev-parse", "HEAD"]), tip);
    assert!(hosting::written::can(&walls).unwrap_err().contains("/mnt/stick"));

    // It is kept now, with all of it, and what comes after goes on: another card, a merge, a clearing.
    assert_eq!(ask(&rig, "place.keep", keep).await["committed"], true);
    assert_eq!(git(&lane, &["status", "--porcelain"]), "");
    worked(&rig, &dir, "shop-2").await;
    let merge = json!({ "item": "shop-1", "as": "merge", "message": "In" });
    assert_eq!(ask(&rig, "place.merge", merge).await["came"], "merged");
    assert!(dir.join("two.md").exists());
    let clear = json!({ "item": "shop-1", "discard": true });
    assert_eq!(ask(&rig, "place.clear", clear).await["came"], "cleared");
    let _ = std::fs::remove_dir_all(at);
}
