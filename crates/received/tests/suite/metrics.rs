//! Metric points: their streams and ids, what is left out, and their values; both encodings.

use received::{Encoding, Limits, metrics};
use serde_json::{Value, json};

use crate::pb::{Attrs, Pb, Under, V, attrs_json, attrs_pb, request_json, request_pb, service};
use crate::pinned::{e, n};

pub const MINUTE: u64 = 60_000_000_000;
/// A moment at the start of a minute.
pub const AT: u64 = 28_333_333 * MINUTE;

/// A metric as a case writes it: its kind, and its points.
#[derive(Debug, Clone)]
pub struct M {
    pub name: &'static str,
    pub unit: &'static str,
    /// `gauge`, `sum`, `histogram`, `exponential_histogram` or `summary`.
    pub kind: &'static str,
    pub temporality: &'static str,
    pub monotonic: bool,
    pub points: Vec<P>,
}

#[derive(Debug, Clone)]
pub struct P {
    pub attrs: Attrs,
    pub start: u64,
    pub time: u64,
    pub value: PV,
    pub flags: u32,
}

#[derive(Debug, Clone, Copy)]
pub enum PV {
    Int(i64),
    Double(f64),
    None,
    /// A histogram's count and sum.
    Hist(u64, Option<f64>),
}

pub fn point(value: PV) -> P {
    P {
        attrs: vec![("route", V::Str("/items"))],
        start: AT - 10 * MINUTE,
        time: AT + 1_000_000_000,
        value,
        flags: 0,
    }
}

pub fn counter(points: Vec<P>) -> M {
    M {
        name: "requests",
        unit: "1",
        kind: "sum",
        temporality: "AGGREGATION_TEMPORALITY_CUMULATIVE",
        monotonic: true,
        points,
    }
}

pub fn gauge(points: Vec<P>) -> M {
    M { name: "memory", unit: "By", kind: "gauge", temporality: "", monotonic: false, points }
}

impl P {
    fn pb(&self, histogram: bool) -> Pb {
        let of = if histogram { "HistogramDataPoint" } else { "NumberDataPoint" };
        let f = |field: &str| n("metrics", of, field);
        let mut point =
            Pb::new().fixed64(f("start_time_unix_nano"), self.start).fixed64(f("time_unix_nano"), self.time);
        point = match self.value {
            PV::Int(value) => point.fixed64(f("as_int"), value as u64),
            PV::Double(value) => point.double(f("as_double"), value),
            PV::None => point,
            PV::Hist(count, sum) => {
                let point = point.fixed64(f("count"), count);
                match sum {
                    Some(sum) => point.double(f("sum"), sum),
                    None => point,
                }
            }
        };
        if self.flags != 0 {
            point = point.varint(f("flags"), u64::from(self.flags));
        }
        Pb([point.0, attrs_pb(f("attributes"), &self.attrs).0].concat())
    }

    fn json(&self) -> Value {
        let mut point = json!({
            "startTimeUnixNano": self.start.to_string(),
            "timeUnixNano": self.time.to_string(),
            "attributes": attrs_json(&self.attrs),
        });
        let double = |value: f64| {
            if value.is_nan() {
                json!("NaN")
            } else if value.is_infinite() {
                json!(if value > 0.0 { "Infinity" } else { "-Infinity" })
            } else {
                json!(value)
            }
        };
        match self.value {
            // A 64-bit integer as a decimal string, as OTLP's JSON exporters send it.
            PV::Int(value) => point["asInt"] = json!(value.to_string()),
            PV::Double(value) => point["asDouble"] = double(value),
            PV::None => {}
            PV::Hist(count, sum) => {
                point["count"] = json!(count.to_string());
                if let Some(sum) = sum {
                    point["sum"] = double(sum);
                }
            }
        }
        if self.flags != 0 {
            point["flags"] = json!(self.flags);
        }
        point
    }
}

impl M {
    pub fn pb(&self) -> Pb {
        let f = |field: &str| n("metrics", "Metric", field);
        let histogram = self.kind == "histogram";
        let (message, points) = match self.kind {
            "gauge" => ("Gauge", "data_points"),
            "sum" => ("Sum", "data_points"),
            "histogram" => ("Histogram", "data_points"),
            "exponential_histogram" => ("ExponentialHistogram", "data_points"),
            _ => ("Summary", "data_points"),
        };
        let mut data =
            Pb::new().msgs(n("metrics", message, points), self.points.iter().map(|one| one.pb(histogram)));
        if !self.temporality.is_empty() {
            data = data.varint(
                n("metrics", message, "aggregation_temporality"),
                e("metrics", "AggregationTemporality", self.temporality) as u64,
            );
        }
        if self.kind == "sum" {
            data = data.varint(n("metrics", "Sum", "is_monotonic"), u64::from(self.monotonic));
        }
        Pb::new().text(f("name"), self.name).text(f("unit"), self.unit).msg(f(self.kind), data)
    }

    pub fn json(&self) -> Value {
        let mut data = json!({ "dataPoints": self.points.iter().map(|one| one.json()).collect::<Vec<_>>() });
        if !self.temporality.is_empty() {
            data["aggregationTemporality"] = json!(e("metrics", "AggregationTemporality", self.temporality));
        }
        if self.kind == "sum" {
            data["isMonotonic"] = json!(self.monotonic);
        }
        let key = match self.kind {
            "exponential_histogram" => "exponentialHistogram",
            other => other,
        };
        json!({ "name": self.name, "unit": self.unit, key: data })
    }
}

/// The points of a request sent both ways, the same both ways.
pub fn both(under: &Under, all: &[M]) -> received::Batch {
    let pb = metrics(
        &request_pb("metrics", under, all.iter().map(M::pb).collect()),
        Encoding::Protobuf,
        &Limits::default(),
    )
    .unwrap();
    let js = metrics(
        &request_json("metrics", under, all.iter().map(M::json).collect()),
        Encoding::Json,
        &Limits::default(),
    )
    .unwrap();
    assert_eq!(pb, js, "the same request read as protobuf and as JSON");
    pb
}

fn one(under: &Under, metric: M) -> Value {
    let batch = both(under, &[metric]);
    assert_eq!(batch.items.len(), 1, "{batch:?}");
    batch.items[0].clone()
}

#[test]
fn a_point_is_made_into_its_metric_its_kind_its_times_its_value_and_its_attributes_written_one_way() {
    let item = one(&service("shop"), counter(vec![point(PV::Int(42))]));
    assert_eq!(
        (&item["service"], &item["scope"], &item["name"], &item["unit"]),
        (&json!("shop"), &json!("lib"), &json!("requests"), &json!("1"))
    );
    assert_eq!(
        (&item["kind"], &item["monotonic"], &item["temporality"]),
        (&json!("sum"), &json!(true), &json!("cumulative"))
    );
    assert_eq!(
        (&item["start"], &item["time"]),
        (&json!((AT - 10 * MINUTE) / 1_000_000), &json!((AT + 1_000_000_000) / 1_000_000))
    );
    assert_eq!(item["value"], json!(42));
    assert_eq!(item["attrs"], json!(r#"{"route":"/items"}"#));
}

#[test]
fn two_workers_of_one_service_are_two_streams_whether_or_not_they_say_their_instance() {
    let worker =
        |attrs: Attrs| one(&Under { resource: attrs, ..service("shop") }, counter(vec![point(PV::Int(1))]));
    let named = |instance: &'static str| {
        vec![("service.name", V::Str("shop")), ("service.instance.id", V::Str(instance))]
    };
    assert_ne!(worker(named("a"))["stream"], worker(named("b"))["stream"]);
    let unnamed = |host: &'static str| vec![("service.name", V::Str("shop")), ("host.name", V::Str(host))];
    assert_ne!(worker(unnamed("a"))["stream"], worker(unnamed("b"))["stream"]);
    // And the scope counts whole: its version too.
    let scoped =
        |version: &'static str| one(&Under { version, ..service("shop") }, counter(vec![point(PV::Int(1))]));
    assert_ne!(scoped("1.0")["stream"], scoped("2.0")["stream"]);
}

#[test]
fn a_cumulative_point_restarted_within_the_minute_is_a_row_of_its_own_and_one_sent_again_is_the_same() {
    let at = |start: u64, time: u64| {
        one(&service("shop"), counter(vec![P { start, time, ..point(PV::Int(1)) }]))["id"].clone()
    };
    let first = at(AT - MINUTE, AT + 1_000_000_000);
    assert_eq!(first, at(AT - MINUTE, AT + 50_000_000_000), "later in the same minute: the same row");
    assert_ne!(first, at(AT + 20_000_000_000, AT + 50_000_000_000), "restarted within the minute");
    assert_ne!(first, at(AT - MINUTE, AT + MINUTE), "the next minute");
}

#[test]
fn a_gauge_is_kept_by_the_minute_with_no_temporality_and_a_delta_point_by_its_time() {
    let gauge_at = |time: u64| one(&service("shop"), gauge(vec![P { time, ..point(PV::Double(0.5)) }]));
    let item = gauge_at(AT);
    assert_eq!(
        (&item["kind"], &item["temporality"], &item["monotonic"]),
        (&json!("gauge"), &Value::Null, &Value::Null)
    );
    assert_eq!(item["value"], json!(0.5));
    assert_eq!(item["id"], gauge_at(AT + 59_000_000_000)["id"]);
    let delta_at = |time: u64| {
        let metric = M {
            temporality: "AGGREGATION_TEMPORALITY_DELTA",
            ..counter(vec![P { time, ..point(PV::Int(3)) }])
        };
        one(&service("shop"), metric)
    };
    assert_eq!(delta_at(AT)["temporality"], json!("delta"));
    assert_ne!(delta_at(AT)["id"], delta_at(AT + 1)["id"], "a delta point by its time to the nanosecond");
}

#[test]
fn attributes_in_another_order_are_the_same_stream_and_a_key_said_twice_is_its_last() {
    let with = |attrs: Attrs| one(&service("shop"), counter(vec![P { attrs, ..point(PV::Int(1)) }]));
    let a = with(vec![("b", V::Int(2)), ("a", V::Str("x"))]);
    let b = with(vec![("a", V::Str("x")), ("b", V::Int(2))]);
    assert_eq!((&a["stream"], &a["attrs"]), (&b["stream"], &b["attrs"]));
    assert_eq!(a["attrs"], json!(r#"{"a":"x","b":2}"#));
    let twice = with(vec![("a", V::Str("first")), ("a", V::Str("last"))]);
    assert_eq!(twice["attrs"], json!(r#"{"a":"last"}"#));
}

#[test]
fn each_kind_of_value_is_written_one_way_an_int_and_an_equal_double_apart_and_nan_as_a_word() {
    let with = |value: V| {
        one(&service("shop"), counter(vec![P { attrs: vec![("v", value)], ..point(PV::Int(1)) }]))["attrs"]
            .clone()
    };
    let cases = [
        (V::Str("a \"quoted\" é"), r#"{"v":"a \"quoted\" é"}"#),
        (V::Bool(true), r#"{"v":true}"#),
        (V::Int(-7), r#"{"v":-7}"#),
        (V::Double(1.0), r#"{"v":1.0}"#),
        (V::Double(0.1), r#"{"v":0.1}"#),
        (V::Double(f64::NAN), r#"{"v":"NaN"}"#),
        (V::Double(f64::NEG_INFINITY), r#"{"v":"-Infinity"}"#),
        (V::Bytes(vec![0, 255, 16]), r#"{"v":"AP8Q"}"#),
        (V::Array(vec![V::Int(1), V::Str("two")]), r#"{"v":[1,"two"]}"#),
        (V::List(vec![("z", V::Int(1)), ("a", V::Bool(false))]), r#"{"v":{"a":false,"z":1}}"#),
    ];
    for (value, written) in cases {
        assert_eq!(with(value.clone()), json!(written), "{value:?}");
    }
    assert_ne!(with(V::Int(1)), with(V::Double(1.0)));
    // A double read back from JSON to the last bit, as protobuf carries it.
    let awkward = 0.1 + 0.2;
    assert_eq!(
        with(V::Double(awkward)),
        json!(format!(r#"{{"v":{}}}"#, serde_json::to_string(&awkward).unwrap()))
    );
}

#[test]
fn a_points_value_that_is_nan_or_infinite_is_kept_as_its_word() {
    let value = |number: f64| one(&service("shop"), gauge(vec![point(PV::Double(number))]))["value"].clone();
    assert_eq!(value(f64::NAN), json!("NaN"));
    assert_eq!(value(f64::INFINITY), json!("Infinity"));
    assert_eq!(value(2.5), json!(2.5));
}

#[test]
fn a_sum_and_a_histogram_of_one_name_are_two_streams() {
    let sum = one(&service("shop"), counter(vec![point(PV::Int(1))]));
    let histogram = M { kind: "histogram", monotonic: false, ..counter(vec![point(PV::Hist(1, Some(1.0)))]) };
    let histogram = one(&service("shop"), histogram);
    assert_ne!(sum["stream"], histogram["stream"]);
    // And by its unit.
    let other_unit = one(&service("shop"), M { unit: "ms", ..counter(vec![point(PV::Int(1))]) });
    assert_ne!(sum["stream"], other_unit["stream"]);
}

#[test]
fn a_histogram_point_says_its_count_and_its_sum_where_it_has_one_and_never_its_buckets() {
    let histogram = |value: PV| M { kind: "histogram", monotonic: false, ..counter(vec![point(value)]) };
    let item = one(&service("shop"), histogram(PV::Hist(12, Some(3.5))));
    assert_eq!((&item["kind"], &item["count"], &item["sum"]), (&json!("histogram"), &json!(12), &json!(3.5)));
    assert!(item.get("value").is_none() && item.get("buckets").is_none(), "{item}");
    let unsummed = one(&service("shop"), histogram(PV::Hist(4, None)));
    assert_eq!((&unsummed["count"], &unsummed["sum"]), (&json!(4), &Value::Null));
}

#[test]
fn a_point_with_no_start_starts_at_nothing() {
    let item = one(&service("shop"), gauge(vec![P { start: 0, ..point(PV::Int(1)) }]));
    assert_eq!(item["start"], json!(0));
}

#[test]
fn exponential_histograms_summaries_and_a_sum_of_no_temporality_are_left_out_and_counted() {
    let cases = [
        M {
            kind: "exponential_histogram",
            temporality: "AGGREGATION_TEMPORALITY_DELTA",
            ..counter(vec![point(PV::None)])
        },
        M { kind: "summary", temporality: "", ..counter(vec![point(PV::None), point(PV::None)]) },
        M { temporality: "AGGREGATION_TEMPORALITY_UNSPECIFIED", ..counter(vec![point(PV::Int(1))]) },
        M {
            kind: "histogram",
            temporality: "AGGREGATION_TEMPORALITY_UNSPECIFIED",
            ..counter(vec![point(PV::Hist(1, None))])
        },
    ];
    let batch = both(&service("shop"), &cases);
    assert!(batch.items.is_empty(), "{batch:?}");
    assert_eq!(batch.left.unsupported, 5);
}

#[test]
fn a_point_with_no_recorded_value_is_left_out_and_not_kept_as_nought() {
    let flagged = P { flags: 1, ..point(PV::Int(0)) };
    let batch = both(&service("shop"), &[gauge(vec![flagged, point(PV::None), point(PV::Int(5))])]);
    assert_eq!(batch.items.len(), 1);
    assert_eq!(batch.items[0]["value"], json!(5));
    assert_eq!(batch.left.no_value, 2);
}

#[test]
fn a_64_bit_integer_is_read_from_json_as_a_string_or_a_number() {
    let point = |value: Value, time: Value| {
        let metric =
            json!({ "name": "n", "gauge": { "dataPoints": [{ "asInt": value, "timeUnixNano": time }] } });
        let body = request_json("metrics", &service("shop"), vec![metric]);
        metrics(&body, Encoding::Json, &Limits::default()).unwrap().items[0].clone()
    };
    let big = i64::MAX - 1;
    assert_eq!(point(json!(big.to_string()), json!("120000000000"))["value"], json!(big));
    assert_eq!(point(json!(7), json!(120_000_000_000u64))["time"], json!(120_000));
}

#[test]
fn a_metric_says_its_data_with_the_points_of_each_time_it_said_it() {
    // A message field sent twice is merged, as protobuf merges it: the points of both.
    let metric = counter(vec![point(PV::Int(1))]).pb();
    let second = Pb::new().msgs(n("metrics", "Sum", "data_points"), [point(PV::Int(2)).pb(false)]);
    let metric = metric.msg(n("metrics", "Metric", "sum"), second);
    let body = request_pb("metrics", &service("shop"), vec![metric]);
    let batch = metrics(&body, Encoding::Protobuf, &Limits::default()).unwrap();
    let values: Vec<&Value> = batch.items.iter().map(|item| &item["value"]).collect();
    assert_eq!(values, [&json!(1), &json!(2)]);
}
