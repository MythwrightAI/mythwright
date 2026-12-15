//! A request brought by a proxy on this device is not taken as coming from
//! this machine (card 1509, `served::came`): what stands in front of the
//! daemon (a private network's serve, a tunnel) asks from 127.0.0.1 for
//! somebody who may be anywhere. So its wrong passwords are counted with
//! everybody else's and not with whoever sits at the machine, it is not
//! told where the data folder is, it neither makes the first account nor
//! stops a factory nobody owns, and a device refused through it is put off
//! by itself. A proxy stands between here, passing on what it is sent and
//! saying whom it is for, and one that says only another address.

use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::Rig;

/// A proxy in front of the daemon at `to`, which adds `adds` (whole header lines) to each request it passes on,
/// and names the daemon as `named` where that is said: its own address. It lasts as long as the test.
async fn proxy(to: &str, adds: &'static str, named: Option<&'static str>) -> String {
    let listening = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let at = format!("http://{}", listening.local_addr().unwrap());
    let daemon = to.trim_start_matches("http://").to_string();
    tokio::spawn(async move {
        while let Ok((mut came, _)) = listening.accept().await {
            let daemon = daemon.clone();
            tokio::spawn(async move {
                let mut sent = Vec::new();
                let head = loop {
                    if let Some(end) = sent.windows(4).position(|four| four == b"\r\n\r\n") {
                        break end;
                    }
                    let mut more = [0; 4096];
                    match came.read(&mut more).await {
                        Ok(read) if read > 0 => sent.extend_from_slice(&more[..read]),
                        _ => return,
                    }
                };
                let asked = String::from_utf8(sent[..head].to_vec()).unwrap();
                let host = named.unwrap_or(&daemon);
                let lines =
                    asked.split("\r\n").filter(|line| !line.to_ascii_lowercase().starts_with("host:"));
                let passed = lines.collect::<Vec<_>>().join("\r\n");
                // One request a connection, so that each is passed on with what is added.
                let passed = format!("{passed}\r\nHost: {host}\r\nConnection: close\r\n{adds}\r\n");
                let mut on = TcpStream::connect(&daemon).await.unwrap();
                on.write_all(passed.as_bytes()).await.unwrap();
                on.write_all(&sent[head + 4..]).await.unwrap();
                let _ = tokio::io::copy_bidirectional(&mut came, &mut on).await;
            });
        }
    });
    at
}

const FOR_SOMEBODY: &str = "X-Forwarded-For: 100.64.0.9\r\nX-Forwarded-Proto: https\r\n";
const FOR_ANOTHER: &str = "X-Forwarded-For: 203.0.113.7, 100.64.0.10\r\n";
/// An address of the device that is not this machine's own: what a proxy that says nothing of itself may name.
const ADDRESS: &str = "100.64.0.1";

/// What `at` answers to `body` sent to `path`, with nobody signed in.
async fn sent(at: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let answer = crate::client().post(format!("{at}{path}")).json(&body).send().await.unwrap();
    (answer.status(), answer.json().await.unwrap_or_default())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn wrong_passwords_brought_by_a_proxy_keep_nobody_at_the_machine_out() {
    let rig = Rig::new().await;
    let through = proxy(&rig.url, FOR_SOMEBODY, None).await;
    let asked = |password: &str| json!({ "email": "ada@example.com", "password": password });
    let mut said = Value::Null;
    for _ in 0..40 {
        said = sent(&through, "/api/auth/login", asked("wrong horse")).await.1;
        if said.to_string().contains("too many wrong passwords") {
            break;
        }
    }
    assert!(said.to_string().contains("too many wrong passwords"), "the guesses are counted: {said}");
    let (status, signed) = sent(&rig.url, "/api/auth/login", asked("correct horse")).await;
    assert_eq!(status, StatusCode::OK, "whoever sits at the machine signs in all the same: {signed}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn where_the_data_folder_is_is_told_to_this_machine_and_not_through_a_proxy() {
    let rig = Rig::new().await;
    let (_, here) = sent(&rig.url, "/api/auth/once/asked", json!({})).await;
    assert!(here["data"].is_string() && here["nonce"].is_string(), "{here}");
    for (adds, named) in [(FOR_SOMEBODY, None), ("", Some(ADDRESS)), ("Via: 1.1 somewhere\r\n", None)] {
        let through = proxy(&rig.url, adds, named).await;
        let (status, told) = sent(&through, "/api/auth/once/asked", json!({})).await;
        assert_eq!(status, StatusCode::OK, "{told}");
        assert!(told["nonce"].is_string() && told.get("data").is_none(), "{adds:?} {named:?}: {told}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_factory_nobody_owns_is_neither_taken_nor_stopped_through_a_proxy() {
    let rig = Rig::fresh().await;
    let ada = json!({ "email": "ada@example.com", "name": "Ada", "password": "correct horse" });
    for (adds, named) in [(FOR_SOMEBODY, None), ("", Some(ADDRESS))] {
        let through = proxy(&rig.url, adds, named).await;
        let (status, said) = sent(&through, "/api/system/stop", json!({})).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{adds:?} {named:?}: {said}");
        let (status, said) = sent(&through, "/api/auth/register", ada.clone()).await;
        assert!(status.is_client_error(), "{adds:?} {named:?}: {status} {said}");
    }
    let (_, meta) = rig.call(Method::GET, "/api/meta", None, None).await;
    assert_eq!(meta["needs_setup"], true, "it is still nobody's");
    let (status, signed) = sent(&rig.url, "/api/auth/register", ada).await;
    assert_eq!((status, signed["account"]["role"].as_str()), (StatusCode::OK, Some("owner")), "{signed}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_device_refused_through_a_proxy_is_put_off_by_itself_and_not_whoever_asks_from_here() {
    let rig = Rig::new().await;
    let (one, another) =
        (proxy(&rig.url, FOR_SOMEBODY, None).await, proxy(&rig.url, FOR_ANOTHER, None).await);
    for path in ["/api/gateway/hello", "/api/gateway/hello2"] {
        let hello = async |at: &str| {
            crate::client()
                .post(format!("{at}{path}"))
                .body("nothing a device says")
                .send()
                .await
                .unwrap()
                .status()
        };
        let mut last = StatusCode::OK;
        for _ in 0..12 {
            last = hello(&one).await;
            if last == StatusCode::TOO_MANY_REQUESTS {
                break;
            }
        }
        assert_eq!(last, StatusCode::TOO_MANY_REQUESTS, "{path}: guesses from one place are put off");
        assert_ne!(
            hello(&another).await,
            StatusCode::TOO_MANY_REQUESTS,
            "{path}: another behind a proxy is not"
        );
        assert_ne!(hello(&rig.url).await, StatusCode::TOO_MANY_REQUESTS, "{path}: nor is this machine");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_begun_over_https_is_kept_in_a_cookie_sent_over_nothing_else() {
    let rig = Rig::new().await;
    let through = proxy(&rig.url, FOR_SOMEBODY, None).await;
    let ada = json!({ "email": "ada@example.com", "password": "correct horse", "page": true });
    let cookie = async |at: &str, path: &str, body: &Value| {
        let answer = crate::client().post(format!("{at}{path}")).json(body).send().await.unwrap();
        answer.headers()[reqwest::header::SET_COOKIE].to_str().unwrap().to_string()
    };
    for (path, body) in [("/api/auth/login", &ada), ("/api/auth/logout", &json!({}))] {
        let secure = cookie(&through, path, body).await;
        assert!(secure.split("; ").any(|part| part == "Secure"), "{path}: {secure}");
        let plain = cookie(&rig.url, path, body).await;
        assert!(
            !plain.contains("Secure"),
            "over plain HTTP a browser would keep none of it: {path}: {plain}"
        );
    }
}

/// Who the connection is from, the host it was asked at and the headers sent with it; whether it is from here, and the
/// place it is counted under.
type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], bool, &'a str);

#[test]
fn a_request_is_from_this_machine_only_where_everything_about_it_says_so() {
    let local = "127.0.0.1:7700";
    let cases: &[Case<'_>] = &[
        ("127.0.0.1", local, &[], true, "127.0.0.1"),
        ("127.0.0.1", "localhost:7700", &[], true, "127.0.0.1"),
        ("127.0.0.1", "try.localhost:7701", &[], true, "127.0.0.1"),
        ("::1", "[::1]:7700", &[], true, "::1"),
        ("::ffff:127.0.0.1", local, &[], true, "127.0.0.1"),
        // From elsewhere, whatever it says of itself: nothing in it changes where it is counted.
        ("192.0.2.4", local, &[], false, "192.0.2.4"),
        ("192.0.2.4", local, &[("x-forwarded-for", "198.51.100.1")], false, "192.0.2.4"),
        // Brought by something on this machine: by an address that is not this machine's, a name, or a header.
        ("127.0.0.1", "100.64.0.1:7700", &[], false, "0.0.0.0"),
        ("127.0.0.1", "box.example.net", &[], false, "0.0.0.0"),
        ("127.0.0.1", "", &[], false, "0.0.0.0"),
        ("127.0.0.1", local, &[("via", "1.1 somewhere")], false, "0.0.0.0"),
        ("127.0.0.1", local, &[("X-Real-IP", "198.51.100.1")], false, "0.0.0.0"),
        ("127.0.0.1", local, &[("x-forwarded-for", "198.51.100.1")], false, "198.51.100.1"),
        ("127.0.0.1", local, &[("x-forwarded-for", "198.51.100.1:5123")], false, "198.51.100.1"),
        ("127.0.0.1", local, &[("x-forwarded-for", "2001:db8::7")], false, "2001:db8::7"),
        // The last is the proxy's own word; what was sent to it is before.
        ("127.0.0.1", local, &[("x-forwarded-for", "127.0.0.1, 198.51.100.1")], false, "198.51.100.1"),
        (
            "127.0.0.1",
            local,
            &[("x-forwarded-for", "10.0.0.1"), ("x-forwarded-for", "198.51.100.1")],
            false,
            "198.51.100.1",
        ),
        // One that says this machine, or nothing that is an address, is still not here.
        ("127.0.0.1", local, &[("x-forwarded-for", "127.0.0.1")], false, "0.0.0.0"),
        ("127.0.0.1", local, &[("x-forwarded-for", "unknown")], false, "0.0.0.0"),
    ];
    for (peer, host, sent, here, place) in cases {
        let mut headers = reqwest::header::HeaderMap::new();
        if !host.is_empty() {
            headers.insert("host", host.parse().unwrap());
        }
        for (name, value) in *sent {
            headers.append(
                reqwest::header::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                value.parse().unwrap(),
            );
        }
        let came = served::came::Came::of(peer.parse().unwrap(), &headers);
        assert_eq!((came.here, came.place), (*here, place.parse().unwrap()), "{peer} {host} {sent:?}");
    }
}

/// Where a connection came from is asked in one place, so that no route takes a proxy for this machine again.
#[test]
fn no_route_asks_where_a_connection_came_from_by_itself() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut asking = Vec::new();
    for krate in ["api", "channelled", "deployed", "paging", "resources", "requests", "served"] {
        let mut folders = vec![crates.join(krate).join("src")];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else if !path.ends_with("served/src/came.rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    for word in ["ConnectInfo", "is_loopback"] {
                        if text.contains(word) {
                            asking.push(format!(
                                "{} says `{word}`",
                                path.strip_prefix(&crates).unwrap().display()
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(
        asking.is_empty(),
        "ask `served::came::Came` instead, which knows a proxy from this machine: {asking:#?}"
    );
}
