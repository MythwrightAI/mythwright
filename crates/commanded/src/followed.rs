//! One's own inbox followed as it is told (`inbox --follow`): what waits
//! unread is printed, and then each line as it is put in the box or told
//! again, a line each, for a person at a terminal or a program reading
//! what it prints.
//!
//! Nothing is looked for on a timer. The box is read once, and again
//! only when the daemon says something was told in it (`inbox.told` on
//! the event stream, which only the box's owner hears), when the stream
//! says it may have missed something (`behind`) or when the daemon is
//! back after it was lost: an event carries no words, which are read
//! through the box's own route as whoever asks may read them then. What
//! was printed is kept by each line's id with how many times it had been
//! told (`count`), so that a telling is printed once however often the
//! box is read, and one told again is printed again.
//!
//! The stream is opened before the box is first read: where the stream
//! begins is fixed as it is opened, so a line told between the two is in
//! the reading or in the stream, and printed once either way. Lost, it
//! is opened again from the place it had got to.
//!
//! **Connected** (`agent connect`, card 1154, E2 of `docs/design/external-agents.md`): an external agent follows
//! its box the same way, with the same stream, place and bookkeeping, but reads what waits for it
//! (`/api/agent/waiting`) in place of the box: whole, by place with a heading for each, as it connects, after
//! `behind` and once it is back; and for each line told, that line alone (`?line=`), so that a box that holds
//! much is not read again for every line. A line the daemon does not answer (read since, passed over) is not
//! printed. Nothing is marked read: a line printed and not read is printed again at the next connect.
//!
//! **Waiting a while** (`agent connect --wait <seconds>`, card 1373): connected the same way, for a program that can
//! only run a command and read what it printed (a coding agent, the MCP door). What waits is printed as connecting
//! prints it, and where nothing did, the first line told after; then it ends, as it does when the time runs out with
//! nothing told, saying so on its error stream. Either way it ends well. Between one wait and the next the agent
//! reads as connected, for the grace its slot says.

use std::collections::HashMap;
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{Client, Unanswered, encode};
use crate::shown::{plain, text};
use served::asked::Asked;

/// How long the stream may say nothing before it is taken for lost: the
/// daemon says it is still there every twenty seconds, and a connection
/// to a machine that went away may never say it broke.
const SILENCE: Duration = Duration::from_secs(60);

/// How long is waited before the daemon is asked again once it was lost,
/// first and at most: a daemon started again is back in a moment.
const FIRST_WAIT: Duration = Duration::from_millis(200);
const LONGEST_WAIT: Duration = Duration::from_secs(2);

/// What a following came to: the daemon gone, to be asked again until it
/// is back, or a refusal, which ends it; or, waiting for one line, a line
/// printed.
enum Ended {
    Lost(String),
    Refused(String),
    Came,
}

impl From<Unanswered> for Ended {
    fn from(unanswered: Unanswered) -> Ended {
        match unanswered {
            Unanswered::Gone(why) => Ended::Lost(why),
            Unanswered::Refused(why) => Ended::Refused(why),
        }
    }
}

/// Follows the box of whoever asks until the program is asked to stop,
/// which ends it well; a credential refused, or a daemon never reached,
/// ends it with why.
pub async fn follow(client: &Client) -> Result<(), String> {
    until_asked(client, Followed::default()).await
}

/// Connects the external agent that asks (`agent connect`): what waited, by place, and then each line as it is
/// told, until the program is asked to stop. Anybody else is refused by the daemon, in a sentence.
pub async fn connect(client: &Client) -> Result<(), String> {
    until_asked(client, Followed { connected: true, ..Followed::default() }).await
}

/// What waits for the external agent that asks, printed once as `agent connect` prints it as it connects, and
/// then it ends (`agent connect --waiting`, card 1157, E5 of `docs/design/external-agents.md`): for whatever asks
/// only now and then and cannot stay, as an app through the MCP door. No stream is opened, so asking says nothing
/// of being connected, and nothing is marked read.
pub async fn waiting(client: &Client) -> Result<(), String> {
    let mut box_ = Followed { connected: true, ..Followed::default() };
    if let Err(Ended::Lost(why) | Ended::Refused(why)) = box_.read(client, None).await {
        return Err(why);
    }
    let cli = brand::CLI;
    eprintln!(
        "{} at {}: each waits until it is read (`{cli} inbox read <line>`), and what is told from now is printed \
         the next time this is asked",
        match box_.printed.len() {
            0 => "nothing waits for you".to_string(),
            1 => "1 line waits for you".to_string(),
            lines => format!("{lines} lines wait for you"),
        },
        client.url
    );
    Ok(())
}

/// How many seconds `agent connect --wait` is to wait, as `said`: a whole number, at least one and at most a day.
pub fn seconds(said: &str) -> Result<u64, String> {
    said.trim().parse::<u64>().ok().filter(|seconds| (1..=86_400).contains(seconds)).ok_or_else(|| {
        format!(
            "`--wait` is how many seconds to wait for something told, a whole number from 1 to 86400 (a day), and \
             `{said}` is not: as `--wait 110`"
        )
    })
}

/// Connects the external agent that asks for at most `seconds`: what waited, or else the first line told, and then it
/// ends; nothing told within the time, it says so and ends (`agent connect --wait`). Ended well either way.
pub async fn wait(client: &Client, seconds: u64) -> Result<(), String> {
    let box_ = Followed { connected: true, one: true, ..Followed::default() };
    let mut asked = Asked::listening();
    let within = tokio::time::timeout(Duration::from_secs(seconds), following(client, box_));
    tokio::select! {
        came = within => match came {
            Ok(came) => came,
            Err(_) => {
                eprintln!("nothing came for you at {} within {seconds} seconds", client.url);
                Ok(())
            }
        },
        () = asked.heard() => Ok(()),
    }
}

async fn until_asked(client: &Client, box_: Followed) -> Result<(), String> {
    // Listened for before anything is asked, so that being asked to stop
    // at any moment ends it well.
    let mut asked = Asked::listening();
    tokio::select! {
        followed = following(client, box_) => followed,
        () = asked.heard() => Ok(()),
    }
}

async fn following(client: &Client, mut box_: Followed) -> Result<(), String> {
    // The first time, a daemon that is not there is said and ends it:
    // there is nothing to go on from.
    let mut stream = client.stream(&box_.path()).await?;
    match box_.read(client, None).await {
        Ok(()) => {}
        Err(Ended::Lost(why) | Ended::Refused(why)) => return Err(why),
        Err(Ended::Came) => {}
    }
    if box_.one {
        if let Some(said) = box_.came() {
            eprintln!("{said} for you at {}", client.url);
            return Ok(());
        }
    } else if box_.connected {
        eprintln!(
            "connected to {}: {}; each line told from now is printed as it comes",
            client.url,
            match box_.printed.len() {
                0 => "nothing waited".to_string(),
                1 => "1 line waited".to_string(),
                lines => format!("{lines} lines waited"),
            }
        );
    }
    loop {
        let lost = match box_.frames(client, &mut stream).await {
            Ended::Lost(why) => why,
            Ended::Refused(why) => return Err(why),
            Ended::Came => {
                eprintln!("{} for you at {}", box_.came().unwrap_or_default(), client.url);
                return Ok(());
            }
        };
        eprintln!("lost the daemon at {} ({lost}); following again once it is back", client.url);
        stream = box_.again(client).await?;
        if box_.one && box_.came().is_some() {
            eprintln!(
                "{} for you at {}, told while it was lost",
                box_.came().unwrap_or_default(),
                client.url
            );
            return Ok(());
        }
        match box_.connected {
            true => eprintln!("the daemon at {} is back; connected again", client.url),
            false => eprintln!("the daemon at {} is back; following your inbox again", client.url),
        }
    }
}

#[derive(Default)]
struct Followed {
    /// How many times each line printed had been told when it was.
    printed: HashMap<String, u64>,
    /// Where the stream had got to, handed back as it was.
    place: Option<String>,
    /// Whether what waits for an external agent is read (`agent connect`), not the box.
    connected: bool,
    /// Whether it ends once anything is printed (`agent connect --wait`).
    one: bool,
}

impl Followed {
    /// What was printed, in a few words, where anything was.
    fn came(&self) -> Option<String> {
        match self.printed.len() {
            0 => None,
            1 => Some("1 line came".to_string()),
            lines => Some(format!("{lines} lines came")),
        }
    }

    /// The stream of what is told in this box, from where it had got to.
    fn path(&self) -> String {
        let since =
            self.place.as_deref().map(|place| format!("&since={}", encode(place))).unwrap_or_default();
        format!("/api/events?topics=inbox.told{since}")
    }

    /// Opens the stream again once the daemon is back, and reads the box
    /// for what was told while it was not followed.
    async fn again(&mut self, client: &Client) -> Result<reqwest::Response, String> {
        let mut wait = FIRST_WAIT;
        loop {
            tokio::time::sleep(wait).await;
            wait = (wait * 2).min(LONGEST_WAIT);
            let stream = match client.stream_or_gone(&self.path()).await {
                Ok(stream) => stream,
                Err(Unanswered::Gone(_)) => continue,
                Err(Unanswered::Refused(why)) => return Err(why),
            };
            match self.read(client, None).await {
                Ok(()) | Err(Ended::Came) => return Ok(stream),
                Err(Ended::Lost(_)) => continue,
                Err(Ended::Refused(why)) => return Err(why),
            }
        }
    }

    /// Reads what the stream says until it is lost or something is
    /// refused.
    async fn frames(&mut self, client: &Client, stream: &mut reqwest::Response) -> Ended {
        let mut buffer: Vec<u8> = Vec::new();
        loop {
            let chunk = match tokio::time::timeout(SILENCE, stream.chunk()).await {
                Err(_) => return Ended::Lost(format!("it said nothing for {} seconds", SILENCE.as_secs())),
                Ok(Err(_)) => return Ended::Lost("the connection was closed".into()),
                Ok(Ok(None)) => return Ended::Lost("the stream ended".into()),
                Ok(Ok(Some(chunk))) => chunk,
            };
            buffer.extend_from_slice(&chunk);
            while let Some(end) = buffer.windows(2).position(|two| two == b"\n\n") {
                let frame: Vec<u8> = buffer.drain(..end + 2).collect();
                if let Err(ended) = self.frame(client, &String::from_utf8_lossy(&frame)).await {
                    return ended;
                }
                if self.one && !self.printed.is_empty() {
                    return Ended::Came;
                }
            }
        }
    }

    /// One frame of the stream: something told, or that something may
    /// have been missed. Its place is kept once what it says is printed.
    async fn frame(&mut self, client: &Client, frame: &str) -> Result<(), Ended> {
        let field = |name: &str| {
            frame.lines().find_map(|line| line.strip_prefix(name)).map(|value| value.trim_start().to_string())
        };
        if field("event:").as_deref() == Some("behind") {
            self.read(client, None).await?;
        } else if let Some(event) = field("data:").and_then(|data| serde_json::from_str::<Value>(&data).ok())
        {
            let data = &event["data"];
            let (line, count) = (text(data, "line"), data["count"].as_u64().unwrap_or(1));
            if event["topic"] == "inbox.told" && count > self.printed.get(line).copied().unwrap_or(0) {
                self.read(client, Some(line)).await?;
            }
        }
        if let Some(place) = field("id:") {
            self.place = Some(place);
        }
        Ok(())
    }

    /// Reads the box and prints, the oldest first, each line that waits
    /// unread (and `told`, which was just told whether or not it has been
    /// read since) that was not printed as told so many times.
    async fn read(&mut self, client: &Client, told: Option<&str>) -> Result<(), Ended> {
        if self.connected {
            return self.waited(client, told).await;
        }
        // What is delivered to whoever asks: of an external agent, the kinds its slot hears, as it hears them now.
        let found = client.get_or_gone("/api/inbox?heard=true").await?;
        let lines = found["lines"].as_array().map_or(&[][..], Vec::as_slice);
        for line in lines.iter().rev() {
            let (id, count) = (text(line, "id"), line["count"].as_u64().unwrap_or(1));
            let waits = line["read"].is_null() || told == Some(id);
            if !waits || count <= self.printed.get(id).copied().unwrap_or(0) {
                continue;
            }
            match client.json {
                true => println!("{}", shown(line)),
                false => println!("{}", plain(&told::printed::line(line).replace(['\n', '\r'], " "))),
            }
            self.printed.insert(id.to_string(), count);
        }
        Ok(())
    }

    /// What waits for an external agent: whole, each place under a heading, or with `told` that line alone where
    /// the daemon answers it. Each line printed once at each count, as the box's are.
    async fn waited(&mut self, client: &Client, told: Option<&str>) -> Result<(), Ended> {
        if let Some(line) = told {
            let found = client.get_or_gone(&format!("/api/agent/waiting?line={}", encode(line))).await?;
            if found["line"].is_object() {
                self.print(client, &found["line"], text(&found, "called"), "");
            }
            return Ok(());
        }
        let found = client.get_or_gone("/api/agent/waiting").await?;
        for place in found["places"].as_array().map_or(&[][..], Vec::as_slice) {
            let lines = place["lines"].as_array().map_or(&[][..], Vec::as_slice);
            let new = |line: &&Value| {
                line["count"].as_u64().unwrap_or(1) > self.printed.get(text(line, "id")).copied().unwrap_or(0)
            };
            let new: Vec<&Value> = lines.iter().filter(new).collect();
            if !new.is_empty() && !client.json {
                println!("{}", plain(text(place, "called")));
            }
            for line in new {
                self.print(client, line, text(place, "called"), "  ");
            }
        }
        if found["more"] == true {
            eprintln!(
                "more waits than one reading hands out: `{} inbox read <line>` the lines dealt with, and what \
                 is left is printed at the next connect",
                brand::CLI
            );
        }
        Ok(())
    }

    /// Prints one line that waits, where it was not printed at this count.
    fn print(&mut self, client: &Client, line: &Value, called: &str, indent: &str) {
        let (id, count) = (text(line, "id"), line["count"].as_u64().unwrap_or(1));
        if count <= self.printed.get(id).copied().unwrap_or(0) {
            return;
        }
        match client.json {
            true => {
                let mut said = shown(line);
                for key in ["since", "card", "settled"] {
                    if !line[key].is_null() {
                        said[key] = line[key].clone();
                    }
                }
                said["called"] = called.into();
                println!("{said}");
            }
            false => {
                let words = told::printed::line(line).replace(['\n', '\r'], " ");
                println!("{indent}{}{}", plain(&words), plain(&beside(line)));
            }
        }
        self.printed.insert(id.to_string(), count);
    }
}

/// A line as a program reads it: what it is, who said it, where, and the
/// words as whoever asks may read them now.
fn shown(line: &Value) -> Value {
    let said = &line["said"];
    let mut shown = json!({
        "id": line["id"],
        "kind": line["kind"],
        "place": line["place"],
        "count": line["count"],
        "read": !line["read"].is_null(),
        "raised": line["raised"],
    });
    let more = if said.is_object() {
        // The message: the one that named whoever asks, or the latest that
        // raised a conversation's line.
        let message = match text(line, "kind") {
            "named" => &line["about"],
            _ => &line["said_by"],
        };
        let called = said["channel_title"].as_str().unwrap_or_else(|| text(said, "channel_name"));
        json!({
            "message": message,
            "thread": said["thread"],
            "from": said["author"],
            "who": said["author_name"],
            "where": called,
            "conversation": said["conversation"] == true,
            "words": said["body"],
        })
    } else if line["on_record"].is_object() {
        // Said on a record that named whoever asks (a card's comment), or a change of a page they follow: the
        // record, who said it as its history has them, and the words or what the change did.
        let on = &line["on_record"];
        json!({
            "message": Value::Null,
            "from": line["from"],
            "who": on["who"],
            "where": on["record"],
            "about": line["about"],
            "words": on.get("did").filter(|did| !did.is_null()).unwrap_or(&on["body"]),
        })
    } else {
        // What a behaviour told: from the factory's bot, in its words.
        let from = text(line, "from");
        json!({
            "message": Value::Null,
            "from": from,
            "who": from.split_once(':').map_or(from, |(_, name)| name),
            "where": Value::Null,
            "about": line["about"],
            "words": line["says"],
        })
    };
    if let (Some(shown), Value::Object(more)) = (shown.as_object_mut(), more) {
        shown.extend(more);
    }
    shown
}

/// What happened since, said after a line that waits: how many said something in its thread after it and who
/// last, or where a card given is now and whether it is settled.
fn beside(line: &Value) -> String {
    let since = &line["since"];
    if let Some(said) = since["said"].as_u64().filter(|said| *said > 0) {
        let last = text(&since["last"], "author_name");
        return format!("  ({said} said since, last by {last})");
    }
    let card = &line["card"];
    match (line["settled"] == true, card["given"] == true) {
        (_, _) if card.is_null() => String::new(),
        (true, false) => "  (settled: given to another since)".to_string(),
        (true, true) => format!("  (settled: in {})", text(card, "column")),
        (false, _) => format!("  (in {})", text(card, "column")),
    }
}
