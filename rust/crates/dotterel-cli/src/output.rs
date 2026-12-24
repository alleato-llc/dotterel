//! Printing results.

use std::io::Write;

use dotterel_core::files::Outcome;

pub enum Failure {
    BrokenPipe,
    Core(dotterel_core::Error),
}

impl From<dotterel_core::Error> for Failure {
    fn from(e: dotterel_core::Error) -> Self {
        Failure::Core(e)
    }
}

impl Failure {
    pub fn from_io(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::BrokenPipe {
            Failure::BrokenPipe
        } else {
            Failure::Core(dotterel_core::Error::Write {
                path: "standard output".into(),
                source: e,
            })
        }
    }
}

pub fn lines(lines: &[String]) -> Result<(), Failure> {
    let mut out = std::io::stdout().lock();
    for line in lines {
        writeln!(out, "{line}").map_err(Failure::from_io)?;
    }
    Ok(())
}

/// `{"output", "format", "style", "columns", "rows", "color"}`.
pub fn json(o: &Outcome) -> String {
    serde_json::json!({
        "output": o.written.as_ref().map(|p| p.display().to_string()),
        "format": o.format.name(),
        "style": o.style.name(),
        "columns": o.columns,
        "rows": o.rows,
        "color": o.color.name(),
    })
    .to_string()
}
