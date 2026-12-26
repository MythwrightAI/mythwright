use serde_json::json;
use windowed::window::figures::Counting;
use windowed::{Answer, Counts, RECORD, read_record};

#[test]
fn a_record_is_read_from_its_row_by_the_columns_said_for_it() {
    let connection = rusqlite::Connection::open_in_memory().unwrap();
    let statement = format!(
        "SELECT {RECORD} FROM (SELECT 'shop-3' AS id, 'shop' AS project, 'board' AS collection, 3 AS number, \
         '{{\"title\":\"Tea\"}}' AS data, 2.5 AS position, 'user:ada' AS created_by, 10 AS created, 20 AS updated, NULL AS edited, NULL AS edited_by, NULL AS written_by)"
    );
    let record = connection.query_row(&statement, [], read_record).unwrap();
    assert_eq!(record.id, "shop-3");
    assert_eq!(record.number, 3);
    assert_eq!(record.data.get("title"), Some(&json!("Tea")));
    assert_eq!((record.position, record.created, record.updated), (2.5, 10, 20));
    assert_eq!(
        (record.edited, record.edited_by),
        (20, None),
        "a row from before was last edited as it was written"
    );
}

#[test]
fn a_window_says_where_it_stands_and_what_was_read_whole_only_where_there_is_something_to_say() {
    let plain = Answer { looked: 4, ..Answer::default() }.json();
    assert_eq!(plain, json!({ "rows": [], "after": null, "before": null, "looked": 4, "short": false }));
    let said = Answer { rank: Some(7), whole_read: Some(90_000), ..Answer::default() }.json();
    assert_eq!(said["rank"], json!(7));
    assert_eq!(said["whole_read"], json!(90_000));
}

#[test]
fn what_was_counted_of_a_view_is_kept_only_while_the_table_is_as_it_was() {
    let counts = Counts::default();
    let counting = Counting { looked: 3, count: 2, ..Counting::default() };
    counts.keep("view".into(), Some(5), (counting.clone(), 42, true));
    assert_eq!(counts.kept("view", Some(5)), Some((counting, 42, true)));
    // Written since: counted again.
    assert_eq!(counts.kept("view", Some(6)), None);
    // A table whose writes are not marked keeps nothing.
    counts.keep("other".into(), None, (Counting::default(), 0, false));
    assert_eq!(counts.kept("other", None), None);
}

#[test]
fn a_record_written_as_a_file_is_read_back_as_it_was() {
    let fields: Vec<String> = ["title", "status", "body"].map(str::to_string).to_vec();
    let mut data = serde_json::Map::new();
    data.insert("title".into(), json!("Tea"));
    data.insert("status".into(), json!("ready"));
    data.insert("body".into(), json!("Steep it."));
    let record = windowed::Record {
        id: windowed::record_id("shop", "notes", 4),
        project: "shop".into(),
        collection: "notes".into(),
        number: 4,
        data,
        position: 4.0,
        created_by: "user:ada".into(),
        created: 1,
        updated: 2,
        edited: 2,
        edited_by: Some("user:bea".into()),
        written_by: None,
        withheld: Default::default(),
    };
    let text = windowed::files::write(&fields, &record);
    assert!(text.starts_with("---\nstatus: \"ready\"\n"));
    assert_eq!(windowed::files::read("shop", "notes", &fields, 4, &text), record);
    assert_eq!(windowed::record_id("shop", "board", 4), "shop-4");
}

#[test]
fn upgrading_keeps_the_cell_authority_and_skips_comments() {
    let db = rusqlite::Connection::open_in_memory().unwrap();
    let (last, prior) = windowed::tables::COLLECTIONS.split_last().unwrap();
    for step in prior {
        db.execute_batch(step).unwrap();
    }
    db.execute_batch(
        r#"
        INSERT INTO records (id,project,collection,number,data,position,created_by,created,updated)
        VALUES ('shop-agents-1','shop','agents',1,'{}',1,'user:owner',1,2),
               ('shop-agents-2','shop','agents',2,'{}',2,'user:owner',1,2),
               ('shop-agents-3','shop','agents',3,'{}',3,'user:owner',1,2),
               ('shop-agents-4','shop','agents',4,'{}',4,'agent:worker',1,1),
               ('shop-agents-5','shop','agents',5,'{}',5,'user:owner',1,2),
               ('shop-agents-6','shop','agents',6,'{}',6,'user:owner',1,1),
               ('shop-agents-7','shop','agents',7,'{}',7,'user:owner',1,1);
        INSERT INTO record_history (record,seq,ts,topic,actor,who,said,data)
        VALUES ('shop-agents-1',1,1,'record.updated','key:gone','','','{}'),
               ('shop-agents-1',2,2,'record.commented','user:owner','','','{}'),
               ('shop-agents-2',3,1,'record.updated','agent:worker','','','{"approved_by":"key:able"}'),
               ('shop-agents-2',4,2,'record.commented','key:gone','','','{}'),
               ('shop-agents-5',5,2,'record.updated','key:old','','','bad json'),
               ('shop-agents-6',6,1,'record.created','user:owner','','','{"by":"key:used"}'),
               ('shop-agents-7',7,1,'record.created','user:owner','','','{}');
    "#,
    )
    .unwrap();
    db.execute_batch(last).unwrap();
    let writer = |id| {
        db.query_row("SELECT written_by FROM records WHERE id=?1", [id], |row| {
            row.get::<_, Option<String>>(0)
        })
        .unwrap()
    };
    assert_eq!(writer("shop-agents-1").as_deref(), Some("key:gone"));
    assert_eq!(writer("shop-agents-2").as_deref(), Some("key:able"));
    assert_eq!(writer("shop-agents-3"), None);
    assert_eq!(writer("shop-agents-4").as_deref(), Some("agent:worker"));
    assert_eq!(writer("shop-agents-5").as_deref(), Some("key:old"));
    assert_eq!(writer("shop-agents-6").as_deref(), Some("key:used"));
    assert_eq!(writer("shop-agents-7").as_deref(), Some("user:owner"));
}
