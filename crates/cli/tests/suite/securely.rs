//! A request sent to an `https://` address by the real program (card 1552): over TLS, to a service whose certificate
//! the machine trusts, by a blueprint and by a saved request alike; and one it does not trust is refused in a sentence,
//! with nothing sent.
//!
//! Linux's alone, where what a program trusts may be said to it as a file (`SSL_CERT_FILE`).
#![cfg(target_os = "linux")]

use crate::daemon::{Daemon, TRUSTS};
use crate::run_in;
use crate::secured::Secured;

const PROBE: &str = r#"
var meta = {
  name: "look",
  version: 1,
  description: "Asks a service how it is.",
  takes: [{ name: "url", kind: "text", says: "Where it is." }],
  does: ["http.request"],
  holds: ["http:send"],
  ends: ["looked"],
};
function next(view) {
  var asked = (view.done || [])[0];
  var ask = { key: "ask", must: true, do: "http.request", with: { url: view.about.url, checks: "status is 200\n$.ok equals true" } };
  return asked && asked.status === "ended" ? { end: "looked", said: { status: asked.output.status } } : { do: [ask] };
}
"#;

#[tokio::test]
async fn a_request_goes_to_an_https_address_whose_certificate_the_machine_trusts() {
    let outside = Secured::start();
    let kept = crate::scratch("securely");
    let (roots, look) = (kept.join("roots.pem"), kept.join("look.js"));
    std::fs::write(&roots, outside.certificate()).unwrap();
    std::fs::write(&look, PROBE).unwrap();
    let trusts = format!("{TRUSTS}{}", roots.display());
    let daemon = Daemon::start_told("serve", None, None, &[trusts.as_str()]).await;
    let run = async |args: &[&str]| run_in(&daemon.dir, &daemon.url, &[], args).await.ok();
    run(&["project", "create", "--bare", "Shop"]).await;

    // A blueprint of one's own, as a weekly look is.
    let url = format!("url={}/weekly", outside.url);
    run(&["blueprint", "load", look.to_str().unwrap()]).await;
    let applied = run(&["apply", "look", "--project", "shop", "--param", &url]).await;
    assert!(outside.asked().contains(&"GET /weekly".to_string()), "{applied}\n{:?}", outside.asked());

    // And a saved request, with the same client.
    let path = format!("{}/health", outside.url);
    let fields = format!("{{\"method\":\"GET\",\"path\":\"{path}\",\"title\":\"Health\"}}");
    run(&["api", "POST", "/api/projects/shop/requests", "--body", &fields]).await;
    let sent = run(&["api", "run", "shop", "health"]).await;
    assert!(sent.contains("\"ok\"") && outside.asked().contains(&"GET /health".to_string()), "{sent}");
    let _ = std::fs::remove_dir_all(&kept);
}

#[tokio::test]
async fn a_service_whose_certificate_the_machine_does_not_trust_is_sent_nothing_and_that_is_said() {
    let outside = Secured::start();
    let kept = crate::scratch("securely-not");
    let look = kept.join("look.js");
    std::fs::write(&look, PROBE).unwrap();
    let daemon = Daemon::start("serve").await;
    let run = async |args: &[&str]| run_in(&daemon.dir, &daemon.url, &[], args).await;
    run(&["project", "create", "--bare", "Shop"]).await.ok();
    run(&["blueprint", "load", look.to_str().unwrap()]).await.ok();
    let why = "answered with a certificate this machine does not trust: nobody this machine trusts vouches for it. \
               Nothing was sent";

    let url = format!("url={}/weekly", outside.url);
    let applied = run(&["apply", "look", "--project", "shop", "--param", &url]).await;
    assert!(format!("{}{}", applied.out, applied.err).contains(why), "{}{}", applied.out, applied.err);

    // A saved request of it is kept, as one of any address is; sent, it is refused for its certificate.
    let path = format!("{}/health", outside.url);
    let fields = serde_json::json!({ "method": "GET", "path": path, "title": "Health" }).to_string();
    run(&["api", "POST", "/api/projects/shop/requests", "--body", &fields]).await.ok();
    let sent = run(&["api", "run", "shop", "health"]).await;
    assert!(sent.code != 0 && sent.err.contains(why), "{}{}", sent.out, sent.err);
    assert!(outside.asked().is_empty(), "{:?}", outside.asked());
    let _ = std::fs::remove_dir_all(&kept);
}
