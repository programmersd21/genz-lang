use std::ops::Range;

use ariadne::{Color, Label, Report, ReportKind, Source};

// byte range into the source string, because line/column math is for people with free time
pub type Span = Range<usize>;

// holds everything we need to publicly shame the user's syntax or runtime choices
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
    pub label: String,
}

impl Diagnostic {
    // constructs a fresh diagnostic; yes, impl Into<String> is just so we don't type .to_string() everywhere
    pub fn new(message: impl Into<String>, span: Span, label: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            span,
            label: label.into(),
        }
    }

    // hands the span and message to ariadne so it looks like rustc is yelling at you
    pub fn render(&self, filename: &str, src: &str) {
        // clamp spans so ariadne doesn't panic on eof
        let end = self.span.end.min(src.len());
        let start = self.span.start.min(end);
        let span = start..end;

        // build the report with a red underline because subtlety is dead
        let report = Report::build(ReportKind::Error, (filename, span.clone()))
            .with_message(format!("💀 SKILL ISSUE: {}", self.message))
            .with_label(
                Label::new((filename, span))
                    .with_message(&self.label)
                    .with_color(Color::Red),
            )
            .finish();

        // ignore print errors; if stderr is broken we have bigger problems
        let _ = report.eprint((filename, Source::from(src)));
    }
}
