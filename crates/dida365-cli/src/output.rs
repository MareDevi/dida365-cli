//! Output rendering helpers shared by every command.

use std::io::Write;

use anstream::{AutoStream, ColorChoice};
use comfy_table::{ContentArrangement, Table, presets::UTF8_FULL};
use owo_colors::OwoColorize;
use serde::Serialize;
use serde_json::Value;

use crate::cli::FormatArg;

/// Rendering format for command output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
    Compact,
    Plain,
}

impl OutputFormat {
    /// Resolve the CLI flags into a format, defaulting to [`OutputFormat::Table`].
    pub fn resolve(format: Option<FormatArg>, json: bool) -> Self {
        match (json, format) {
            (true, _) => Self::Json,
            (false, Some(FormatArg::Table)) => Self::Table,
            (false, Some(FormatArg::Json)) => Self::Json,
            (false, Some(FormatArg::Compact)) => Self::Compact,
            (false, Some(FormatArg::Plain)) => Self::Plain,
            (false, None) => Self::Table,
        }
    }
}

/// Writes command output in the selected format, with color handling.
#[derive(Debug, Clone)]
pub struct OutputWriter {
    format: OutputFormat,
    choice: ColorChoice,
}

impl OutputWriter {
    /// Build a writer; `no_color` forces [`ColorChoice::Never`].
    pub fn new(format: OutputFormat, no_color: bool) -> Self {
        let choice = if no_color {
            ColorChoice::Never
        } else {
            ColorChoice::Auto
        };
        Self { format, choice }
    }

    /// Selected format.
    pub fn format(&self) -> OutputFormat {
        self.format
    }

    fn stream(&self) -> AutoStream<std::io::Stdout> {
        AutoStream::new(std::io::stdout(), self.choice)
    }

    /// Print one line of plain text.
    pub fn message(&self, message: &str) -> anyhow::Result<()> {
        let mut stream = self.stream();
        writeln!(stream, "{message}")?;
        Ok(())
    }

    /// Print one line of success text (green when color is enabled).
    pub fn success(&self, message: &str) -> anyhow::Result<()> {
        self.message(&format!("{}", message.green()))
    }

    /// Print one line of warning text (yellow when color is enabled).
    pub fn warning(&self, message: &str) -> anyhow::Result<()> {
        self.message(&format!("{}", message.yellow()))
    }

    /// Print a value as JSON: pretty for [`OutputFormat::Json`], single-line for
    /// [`OutputFormat::Compact`], pretty for the remaining formats.
    pub fn json<T: Serialize + ?Sized>(&self, value: &T) -> anyhow::Result<()> {
        self.message(&render_json(value, self.format)?)
    }

    /// Print a table with the given header and rows.
    pub fn table(&self, headers: &[&str], rows: &[Vec<String>]) -> anyhow::Result<()> {
        self.message(&render_table(headers, rows))
    }

    /// Render a value according to the selected format.
    ///
    /// `Table` prints a UTF8 table from `headers`/`rows`, `Json` prints pretty
    /// JSON, `Compact` prints single-line JSON, and `Plain` prints tab-separated
    /// rows without a header or box borders.
    pub fn render_table_or_json<T: Serialize + ?Sized>(
        &self,
        value: &T,
        headers: &[&str],
        rows: &[Vec<String>],
    ) -> anyhow::Result<()> {
        match self.format {
            OutputFormat::Table => self.message(&render_table(headers, rows)),
            OutputFormat::Json | OutputFormat::Compact => self.json(value),
            OutputFormat::Plain => self.message(&render_plain(rows)),
        }
    }

    /// Print key/value pairs in the selected format.
    pub fn kv(&self, rows: &[(String, String)]) -> anyhow::Result<()> {
        match self.format {
            OutputFormat::Table => {
                let rows: Vec<Vec<String>> = rows
                    .iter()
                    .map(|(key, value)| vec![key.clone(), value.clone()])
                    .collect();
                self.table(&["Key", "Value"], &rows)
            }
            OutputFormat::Json | OutputFormat::Compact => self.json(&kv_map(rows)),
            OutputFormat::Plain => {
                let rendered: Vec<String> = rows
                    .iter()
                    .map(|(key, value)| format!("{key}\t{value}"))
                    .collect();
                if rendered.is_empty() {
                    return Ok(());
                }
                self.message(&rendered.join("\n"))
            }
        }
    }
}

fn render_json<T: Serialize + ?Sized>(
    value: &T,
    format: OutputFormat,
) -> serde_json::Result<String> {
    if format == OutputFormat::Compact {
        serde_json::to_string(value)
    } else {
        serde_json::to_string_pretty(value)
    }
}

fn kv_map(rows: &[(String, String)]) -> serde_json::Map<String, Value> {
    rows.iter()
        .map(|(key, value)| (key.clone(), Value::String(value.clone())))
        .collect()
}

/// Render rows as tab-separated lines without a header.
pub fn render_plain(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|row| row.join("\t"))
        .collect::<Vec<String>>()
        .join("\n")
}

/// Render a table to a string.
pub fn render_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(headers);
    for row in rows {
        table.add_row(row);
    }
    table.to_string()
}

/// Print a plain message to stdout.
pub fn print_message(message: &str) -> anyhow::Result<()> {
    OutputWriter::new(OutputFormat::Plain, false).message(message)
}

/// Print a value as pretty JSON to stdout.
pub fn print_json<T: Serialize + ?Sized>(value: &T) -> anyhow::Result<()> {
    OutputWriter::new(OutputFormat::Json, false).json(value)
}

/// Print a table to stdout.
pub fn print_table(headers: &[&str], rows: &[Vec<String>]) -> anyhow::Result<()> {
    OutputWriter::new(OutputFormat::Table, false).table(headers, rows)
}

/// Print key/value pairs to stdout.
pub fn print_kv(rows: &[(String, String)]) -> anyhow::Result<()> {
    OutputWriter::new(OutputFormat::Table, false).kv(rows)
}

/// Mask a secret, keeping a short prefix and suffix for identification.
pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return "*".repeat(chars.len().max(1));
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}...{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_formats() {
        assert_eq!(OutputFormat::resolve(None, false), OutputFormat::Table);
        assert_eq!(OutputFormat::resolve(None, true), OutputFormat::Json);
        assert_eq!(
            OutputFormat::resolve(Some(FormatArg::Compact), false),
            OutputFormat::Compact
        );
        assert_eq!(
            OutputFormat::resolve(Some(FormatArg::Plain), false),
            OutputFormat::Plain
        );
        assert_eq!(
            OutputFormat::resolve(Some(FormatArg::Table), true),
            OutputFormat::Json
        );
    }

    #[test]
    fn masks_secrets() {
        assert_eq!(mask_secret("abc"), "***");
        assert_eq!(mask_secret(""), "*");
        assert_eq!(mask_secret("12345678"), "********");
        assert_eq!(mask_secret("123456789"), "1234...6789");
        assert_eq!(mask_secret("abcdefghijklmnop"), "abcd...mnop");
    }

    #[test]
    fn renders_table_with_headers() {
        let rendered = render_table(&["A", "B"], &[vec!["1".into(), "2".into()]]);
        assert!(rendered.contains('A'));
        assert!(rendered.contains('B'));
        assert!(rendered.contains('1'));
        assert!(rendered.contains('2'));
    }

    #[test]
    fn all_formats_render_distinctly() {
        let value = serde_json::json!({"a": 1, "b": "two"});
        let pretty = render_json(&value, OutputFormat::Json).expect("pretty json");
        let compact = render_json(&value, OutputFormat::Compact).expect("compact json");
        assert!(pretty.contains('\n'));
        assert!(pretty.contains("\"a\": 1"));
        assert!(!compact.contains('\n'));
        assert!(compact.contains("\"a\":1"));

        let table = render_table(&["A"], &[vec!["1".into()]]);
        assert!(table.contains('A'));
        assert!(table.contains('1'));

        let plain = render_plain(&[vec!["1".into(), "2".into()]]);
        assert_eq!(plain, "1\t2");
        assert!(!plain.contains('A'));

        let map = kv_map(&[("k".into(), "v".into())]);
        assert_eq!(map["k"], "v");
    }
}
