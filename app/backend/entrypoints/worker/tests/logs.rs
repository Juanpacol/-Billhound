mod common;

use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
};

use billhound_worker::handle;
use common::{Setup, extracted, files_arrived, key};
use serde_json::Value;

#[derive(Clone, Default)]
struct Output(Arc<Mutex<Vec<u8>>>);

impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// One test only, because the log output is shared by the whole process.
#[tokio::test]
async fn each_step_writes_one_json_line_without_private_data() {
    let output = Output::default();
    let writer = output.clone();
    tracing_subscriber::fmt()
        .json()
        .with_writer(move || writer.clone())
        .init();

    let setup = Setup::new(Ok(extracted()));
    let id = setup.upload().await;
    let event = files_arrived(&["invoices/private-key.pdf".into(), key(id)]);
    handle(event, &setup.process).await.unwrap();

    let text = String::from_utf8(output.0.lock().unwrap().clone()).unwrap();
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let steps: Vec<_> = lines
        .iter()
        .map(|line| &line["fields"])
        .filter(|fields| !fields["step"].is_null())
        .collect();

    let names: Vec<_> = steps.iter().map(|fields| &fields["step"]).collect();
    assert_eq!(names, ["download", "read", "validate", "check", "save"]);
    for fields in &steps {
        assert_eq!(fields["invoice_id"], id.to_string());
        assert_eq!(fields["result"], "ok");
        assert!(fields["duration_ms"].is_u64());
    }
    assert_eq!(steps[1]["model"], "fake");
    assert_eq!(steps[1]["input_tokens"], 0);

    let text = text.to_lowercase();
    for private in ["private", "98765", "9876543", "invoices/", "http"] {
        assert!(!text.contains(private), "{private} is in the log: {text}");
    }
}
