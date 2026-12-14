//! What the daemon answers, gzipped for whoever says they take it (card 1296, `served::squeezed`): the client's files
//! and the API's lists, each as it was written once inflated; never what is posted, small, a stream or a part.

use std::io::Read;

use reqwest::StatusCode;
use reqwest::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, VARY};

use crate::Rig;
use crate::client::rig_with_client;

/// What `bytes` are, inflated.
fn inflated(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out).expect("gzip");
    out
}

/// `path` asked with `accept` (nothing for no `Accept-Encoding`), with the rig's token: its status, how it is
/// encoded, what it varies by and its bytes as they came.
async fn asked(
    rig: &Rig,
    path: &str,
    accept: Option<&str>,
) -> (StatusCode, Option<String>, Option<String>, Vec<u8>) {
    let mut request = crate::client().get(format!("{}{path}", rig.url)).bearer_auth(&rig.token);
    if let Some(accept) = accept {
        request = request.header(ACCEPT_ENCODING, accept);
    }
    let response = request.send().await.unwrap();
    let header = |name| {
        response
            .headers()
            .get(name)
            .map(|value: &reqwest::header::HeaderValue| value.to_str().unwrap().to_string())
    };
    let (encoding, vary) = (header(CONTENT_ENCODING), header(VARY));
    (response.status(), encoding, vary, response.bytes().await.unwrap().to_vec())
}

#[tokio::test]
async fn the_clients_files_are_gzipped_for_whoever_takes_gzip_and_sent_as_they_are_to_whoever_does_not() {
    let (rig, client) = rig_with_client("one").await;
    // A script of the size the client's are, much of it the same words again, as a script is.
    let script: String =
        (0..2000).map(|n| format!("export const line{n} = 'what the client says';\n")).collect();
    std::fs::write(client.join("assets/chunk-big.js"), &script).unwrap();

    let (status, encoding, vary, gzipped) =
        asked(&rig, "/assets/chunk-big.js", Some("gzip, deflate, br")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(encoding.as_deref(), Some("gzip"));
    assert_eq!(vary.as_deref(), Some("accept-encoding"), "nothing in between hands one asker's to another");
    assert!(gzipped.len() * 10 < script.len(), "{} bytes for {}", gzipped.len(), script.len());
    assert_eq!(inflated(&gzipped), script.as_bytes());
    // Kept once compressed: the same bytes again.
    assert_eq!(asked(&rig, "/assets/chunk-big.js", Some("gzip")).await.3, gzipped);

    // Whoever does not say they take it, or says they take it not at all, is sent it as it is.
    for accept in [None, Some("identity"), Some("gzip;q=0"), Some("br")] {
        let (status, encoding, vary, plain) = asked(&rig, "/assets/chunk-big.js", accept).await;
        assert_eq!((status, encoding), (StatusCode::OK, None), "{accept:?}");
        assert_eq!(vary.as_deref(), Some("accept-encoding"), "{accept:?}");
        assert_eq!(plain, script.as_bytes(), "{accept:?}");
    }
    // The entry page too, which changes and is compressed each time it is asked for, where it is large enough.
    let page: String = std::fs::read_to_string(client.join("index.html")).unwrap();
    let padded =
        page.replace("<!doctype html>", &format!("<!doctype html><!-- {} -->", "words ".repeat(400)));
    std::fs::write(client.join("index.html"), &padded).unwrap();
    let (_, encoding, _, bytes) = asked(&rig, "/", Some("gzip")).await;
    assert_eq!(encoding.as_deref(), Some("gzip"));
    assert_eq!(inflated(&bytes), padded.as_bytes());
}

#[tokio::test]
async fn the_apis_answers_are_gzipped_where_they_are_read_and_worth_it_and_never_what_is_posted_small_or_a_stream()
 {
    let rig = Rig::new().await;
    // What a client reads first: as large as a list is, gzipped, and the same once inflated.
    let plain = asked(&rig, "/api/meta", None).await.3;
    assert!(plain.len() > 2048, "{}", plain.len());
    let (status, encoding, _, gzipped) = asked(&rig, "/api/meta", Some("gzip")).await;
    assert_eq!((status, encoding.as_deref()), (StatusCode::OK, Some("gzip")));
    // Where the journals are moves as the factory goes on between the two (card 1320); the rest is the same.
    let without_at = |bytes: &[u8]| {
        let mut read: serde_json::Value = serde_json::from_slice(bytes).unwrap();
        read.as_object_mut().unwrap().remove("at");
        read
    };
    assert_eq!(without_at(&inflated(&gzipped)), without_at(&plain));

    // Too small to be worth it.
    let (_, encoding, vary, _) = asked(&rig, "/api/me", Some("gzip")).await;
    assert!(asked(&rig, "/api/me", None).await.3.len() < 1024);
    assert_eq!((encoding, vary), (None, None));

    // A refusal is not compressed, whatever its size.
    let (status, encoding, _, _) = asked(&rig, "/api/projects/nowhere", Some("gzip")).await;
    assert_eq!((status, encoding), (StatusCode::NOT_FOUND, None));

    // What is posted is answered as it is, however large: a secret handed out once (a key made, an invitation) is
    // answered to a post, and is never in a body compressed beside what the asker sent.
    let words = "Some words of a page, said again and again. ".repeat(200);
    let response = crate::client()
        .post(format!("{}/api/preview", rig.url))
        .bearer_auth(&rig.token)
        .header(ACCEPT_ENCODING, "gzip")
        .json(&serde_json::json!({ "source": words }))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers().get(CONTENT_ENCODING), None);
    assert!(response.bytes().await.unwrap().len() > 4096);

    // The event stream is never held to be compressed: it is answered at once, as it is.
    let stream = crate::client()
        .get(format!("{}/api/events", rig.url))
        .bearer_auth(&rig.token)
        .header(ACCEPT_ENCODING, "gzip")
        .send()
        .await
        .unwrap();
    assert_eq!(stream.status(), StatusCode::OK);
    assert!(stream.headers()[CONTENT_TYPE].to_str().unwrap().starts_with("text/event-stream"));
    assert_eq!(stream.headers().get(CONTENT_ENCODING), None);
}
