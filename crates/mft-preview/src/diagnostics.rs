//! Keep detailed evidence local. Only the fixed fields in Sample cross the OTLP boundary.
use opentelemetry_proto::tonic::{
    collector::{
        logs::v1::ExportLogsServiceRequest, metrics::v1::ExportMetricsServiceRequest,
        trace::v1::ExportTraceServiceRequest,
    },
    common::v1::{AnyValue, KeyValue, any_value},
    logs::v1::{LogRecord, ResourceLogs, ScopeLogs},
    metrics::v1::{
        Gauge, Metric, NumberDataPoint, ResourceMetrics, ScopeMetrics, metric, number_data_point,
    },
    resource::v1::Resource,
    trace::v1::{ResourceSpans, ScopeSpans, Span},
};
use prost::Message;
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

#[derive(Clone, Copy, serde::Serialize)]
struct Timing {
    update: u64,
    scene: u64,
    ui: u64,
}
fn ns(d: Duration) -> u64 {
    d.as_nanos().try_into().unwrap_or(u64::MAX)
}

#[derive(Default, serde::Serialize)]
struct Memory {
    resident_bytes: Option<u64>,
    peak_resident_bytes: Option<u64>,
    threads: Option<u64>,
}
fn memory(status: &str) -> Memory {
    let field = |key: &str| {
        status
            .lines()
            .find_map(|s| s.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
    };
    Memory {
        resident_bytes: field("VmRSS:").and_then(|v| v.checked_mul(1024)),
        peak_resident_bytes: field("VmHWM:").and_then(|v| v.checked_mul(1024)),
        threads: field("Threads:"),
    }
}
struct Sample {
    trace: Uuid,
    ids: [u64; 4],
    end: u64,
    timing: Timing,
    memory: Memory,
    capture: bool,
}
impl Sample {
    fn spans(&self) -> Vec<Span> {
        let t = self.timing;
        let ui = self.end - t.ui;
        let scene = ui - t.scene;
        let start = scene - t.update;
        let root = self.ids[0].to_be_bytes().to_vec();
        [
            ("preview.frame", start, self.end),
            ("preview.update", start, scene),
            ("preview.scene", scene, ui),
            ("preview.ui", ui, self.end),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (name, a, b))| Span {
            name: name.into(),
            kind: 1,
            trace_id: self.trace.as_bytes().to_vec(),
            span_id: self.ids[i].to_be_bytes().to_vec(),
            parent_span_id: if i == 0 { vec![] } else { root.clone() },
            start_time_unix_nano: a,
            end_time_unix_nano: b,
            flags: 1,
            ..Default::default()
        })
        .collect()
    }
    fn metrics(&self) -> Vec<Metric> {
        let t = self.timing;
        [
            (
                "preview.frame.duration",
                "ns",
                Some(t.update + t.scene + t.ui),
            ),
            ("preview.scene.duration", "ns", Some(t.scene)),
            ("preview.ui.duration", "ns", Some(t.ui)),
            ("process.memory.usage", "By", self.memory.resident_bytes),
            ("process.thread.count", "{thread}", self.memory.threads),
        ]
        .into_iter()
        .filter_map(|(name, unit, value)| {
            let point = NumberDataPoint {
                time_unix_nano: self.end,
                value: Some(number_data_point::Value::AsInt(value?.try_into().ok()?)),
                ..Default::default()
            };
            Some(Metric {
                name: name.into(),
                unit: unit.into(),
                data: Some(metric::Data::Gauge(Gauge {
                    data_points: vec![point],
                })),
                ..Default::default()
            })
        })
        .collect()
    }
    fn requests(&self) -> [(&'static str, Vec<u8>); 3] {
        let resource = Some(Resource {
            attributes: [
                ("service.name", "mft-preview"),
                ("service.version", env!("CARGO_PKG_VERSION")),
            ]
            .map(|(key, v)| KeyValue {
                key: key.into(),
                value: Some(string(v)),
                ..Default::default()
            })
            .to_vec(),
            ..Default::default()
        });
        let spans = self.spans();
        let record = LogRecord {
            time_unix_nano: self.end,
            severity_number: 9,
            severity_text: "INFO".into(),
            trace_id: spans[0].trace_id.clone(),
            span_id: spans[0].span_id.clone(),
            flags: 1,
            body: Some(string(if self.capture {
                "preview.feedback.frame"
            } else {
                "preview.frame.sample"
            })),
            ..Default::default()
        };
        let traces = ExportTraceServiceRequest {
            resource_spans: vec![ResourceSpans {
                resource: resource.clone(),
                scope_spans: vec![ScopeSpans {
                    spans,
                    ..Default::default()
                }],
                ..Default::default()
            }],
        };
        let logs = ExportLogsServiceRequest {
            resource_logs: vec![ResourceLogs {
                resource: resource.clone(),
                scope_logs: vec![ScopeLogs {
                    log_records: vec![record],
                    ..Default::default()
                }],
                ..Default::default()
            }],
        };
        let metrics = ExportMetricsServiceRequest {
            resource_metrics: vec![ResourceMetrics {
                resource,
                scope_metrics: vec![ScopeMetrics {
                    metrics: self.metrics(),
                    ..Default::default()
                }],
                ..Default::default()
            }],
        };
        [
            ("traces", traces.encode_to_vec()),
            ("logs", logs.encode_to_vec()),
            ("metrics", metrics.encode_to_vec()),
        ]
    }
}
fn string(v: &str) -> AnyValue {
    AnyValue {
        value: Some(any_value::Value::StringValue(v.into())),
    }
}

fn local(endpoint: &str) -> bool {
    reqwest::Url::parse(endpoint).is_ok_and(|u| {
        u.scheme() == "http"
            && matches!(u.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
            && u.username().is_empty()
            && u.password().is_none()
            && u.query().is_none()
            && u.fragment().is_none()
    })
}

fn export(rx: mpsc::Receiver<Sample>, endpoint: &str) {
    let Ok(client) = reqwest::blocking::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_millis(350))
        .build()
    else {
        log::warn!("Cannot initialize OTLP client");
        return;
    };
    let mut failed = false;
    for sample in rx {
        for (signal, body) in sample.requests() {
            let result = client
                .post(format!("{endpoint}/v1/{signal}"))
                .header("Content-Type", "application/x-protobuf")
                .body(body)
                .send();
            if !result.is_ok_and(|r| r.status().is_success()) && !failed {
                log::warn!("Local OTLP {signal} export failed. Further errors suppressed.");
                failed = true;
            }
        }
    }
}

pub struct Recorder {
    profile: VecDeque<Timing>,
    last: Option<Instant>,
    capture: Value,
    worker: Option<(mpsc::SyncSender<Sample>, thread::JoinHandle<()>)>,
}
impl Recorder {
    pub fn new() -> Self {
        let endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
            .unwrap_or_else(|_| "http://127.0.0.1:4318".into());
        let disabled =
            std::env::var("OTEL_SDK_DISABLED").is_ok_and(|v| v.eq_ignore_ascii_case("true"));
        let worker = (!disabled && local(&endpoint)).then(|| {
            let (tx, rx) = mpsc::sync_channel(1);
            (
                tx,
                thread::spawn(move || export(rx, endpoint.trim_end_matches('/'))),
            )
        });
        Self {
            profile: VecDeque::new(),
            last: None,
            capture: Value::Null,
            worker,
        }
    }
    pub fn frame(&mut self, start: Instant, scene: Instant, overlay: Instant, capture: bool) {
        let now = Instant::now();
        let timing = Timing {
            update: ns(scene - start),
            scene: ns(overlay - scene),
            ui: ns(now - overlay),
        };
        if self.profile.len() == 60 {
            self.profile.pop_front();
        }
        self.profile.push_back(timing);
        if !capture
            && (self.worker.is_none()
                || self
                    .last
                    .is_some_and(|last| now - last < Duration::from_secs(10)))
        {
            return;
        }
        self.last = Some(now);
        let sample = Sample {
            trace: Uuid::new_v4(),
            ids: std::array::from_fn(|_| Uuid::new_v4().as_u64_pair().0),
            end: ns(SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()),
            timing,
            memory: memory(&std::fs::read_to_string("/proc/self/status").unwrap_or_default()),
            capture,
        };
        if capture {
            let spans = sample
                .spans()
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    json!({
                        "name":s.name, "span_id":format!("{:016x}",sample.ids[i]),
                        "parent_span_id":(i!=0).then(||format!("{:016x}",sample.ids[0])),
                        "start_unix_ns":s.start_time_unix_nano, "end_unix_ns":s.end_time_unix_nano
                    })
                })
                .collect::<Vec<_>>();
            self.capture = json!({
                "metrics":sample.memory,"profile_ns":self.profile,
                "trace_id":sample.trace.simple().to_string(),"spans":spans,
                "logs":crate::session::search(&crate::session::Search::default())
            });
        }
        if let Some((tx, _)) = &self.worker
            && tx.try_send(sample).is_err()
        {
            log::warn!("Skipped OTLP sample, exporter busy");
        }
    }
    pub fn snapshot(&mut self) -> Value {
        self.capture.take()
    }
    pub fn finish(&mut self) {
        if let Some((tx, worker)) = self.worker.take() {
            drop(tx);
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_loopback_http_collectors() {
        assert!(local("http://127.0.0.1:4318"));
        assert!(local("http://[::1]:4318"));
        assert!(!local("http://127.0.0.1.example.org"));
        assert!(!local("http://localhost@remote.example"));
        assert!(!local("http://user@localhost"));
    }

    #[test]
    fn report_matches_otlp_payloads() -> anyhow::Result<()> {
        let (tx, rx) = mpsc::sync_channel(1);
        let mut recorder = Recorder {
            profile: VecDeque::new(),
            worker: Some((tx, thread::spawn(|| {}))),
            last: None,
            capture: Value::Null,
        };
        let now = Instant::now();
        for _ in 0..65 {
            recorder.last = Some(now);
            recorder.frame(now, now, now, false);
        }
        recorder.frame(now, now, now, true);
        let report = recorder.snapshot();
        assert_eq!(report["profile_ns"].as_array().unwrap().len(), 60);
        let mut sample = rx.try_recv()?;
        sample.memory = memory("VmRSS:  42 kB\nThreads: 8\n");
        assert_eq!(sample.memory.resident_bytes, Some(42 * 1024));
        let [(_, trace), (_, log), (_, metrics)] = sample.requests();
        let trace = ExportTraceServiceRequest::decode(trace.as_slice())?;
        let spans = &trace.resource_spans[0].scope_spans[0].spans;
        assert_eq!(spans.len(), 4);
        assert_eq!(
            report["trace_id"],
            Uuid::from_slice(&spans[0].trace_id)?.simple().to_string()
        );
        for span in &spans[1..] {
            assert_eq!(span.parent_span_id, spans[0].span_id);
        }
        let log = ExportLogsServiceRequest::decode(log.as_slice())?;
        let record = &log.resource_logs[0].scope_logs[0].log_records[0];
        assert_eq!(record.span_id, spans[0].span_id);
        assert_eq!(record.trace_id, spans[0].trace_id);
        let metrics = ExportMetricsServiceRequest::decode(metrics.as_slice())?;
        assert_eq!(
            metrics.resource_metrics[0].scope_metrics[0].metrics.len(),
            5
        );
        recorder.finish();
        Ok(())
    }
}
