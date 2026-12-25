//! Prometheus text exposition format, version 0.0.4.

use std::fmt::Display;

#[cfg(test)]
mod tests;

pub type Label = (&'static str, String);

#[derive(Clone, Copy)]
pub enum Kind {
    Gauge,
    Counter,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Gauge => "gauge",
            Self::Counter => "counter",
        }
    }
}

#[derive(Default)]
pub struct Exposition {
    text: String,
}

impl Exposition {
    pub fn gauge(&mut self, name: &str, help: &str, value: impl Display) {
        self.family(Kind::Gauge, name, help, [(vec![], value)]);
    }

    pub fn counter(&mut self, name: &str, help: &str, value: impl Display) {
        self.family(Kind::Counter, name, help, [(vec![], value)]);
    }

    /// Writes one metric with all of its samples, or nothing when there are no samples.
    pub fn family<V: Display>(
        &mut self,
        kind: Kind,
        name: &str,
        help: &str,
        samples: impl IntoIterator<Item = (Vec<Label>, V)>,
    ) {
        let mut samples = samples.into_iter().peekable();
        if samples.peek().is_none() {
            return;
        }
        self.text.push_str(&format!("# HELP {name} {help}\n# TYPE {name} {}\n", kind.name()));
        for (labels, value) in samples {
            self.text.push_str(&format!("{name}{} {value}\n", format_labels(&labels)));
        }
    }

    pub fn into_text(self) -> String {
        self.text
    }
}

fn format_labels(labels: &[Label]) -> String {
    if labels.is_empty() {
        return String::new();
    }
    let pairs: Vec<String> =
        labels.iter().map(|(name, value)| format!("{name}=\"{}\"", escape_label_value(value))).collect();
    format!("{{{}}}", pairs.join(","))
}

/// The backslash goes first so that the escapes added afterwards are not escaped again.
fn escape_label_value(value: &str) -> String {
    value.replace('\\', r"\\").replace('"', "\\\"").replace('\n', r"\n")
}
