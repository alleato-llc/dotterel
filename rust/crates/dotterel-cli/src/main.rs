//! `dotterel`: parse, gather facts about the terminal, hand a `RenderForm` to
//! the core, print what comes back. Results on stdout, everything else on
//! stderr.

mod args;
mod output;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use clap::Parser;
use dotterel_core::adjust::Adjust;
use dotterel_core::files::{self, RenderForm};
use dotterel_core::report;
use dotterel_core::storage::Disk;
use dotterel_core::terminal::Terminal;

use args::{Cli, Command, RenderArgs};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Styles) => output::lines(&report::styles()),
        Some(Command::Palettes) => output::lines(&report::palettes()),
        Some(Command::Tui { image }) => {
            if let Err(e) = dotterel_tui::run(image, terminal()) {
                eprintln!("dotterel: the terminal UI stopped: {e}");
                return ExitCode::FAILURE;
            }
            Ok(())
        }
        None => render(cli.render),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        // A closed pipe (`dotterel x.png | head`) is the reader's choice, not an error.
        Err(output::Failure::BrokenPipe) => ExitCode::SUCCESS,
        Err(output::Failure::Core(e)) => {
            eprintln!("dotterel: {e}");
            ExitCode::FAILURE
        }
    }
}

fn terminal() -> Terminal {
    let env = |name| std::env::var(name).ok().filter(|v| !v.is_empty());
    Terminal {
        stdout_is_tty: std::io::stdout().is_terminal(),
        size: terminal_size::terminal_size_of(std::io::stdout())
            .map(|(w, h)| (w.0 as usize, h.0 as usize)),
        colorterm: env("COLORTERM"),
        term: env("TERM"),
        no_color: env("NO_COLOR").is_some(),
    }
}

fn form(a: RenderArgs) -> RenderForm {
    RenderForm {
        input: a.image,
        output: a.out,
        format: a.format.map(Into::into),
        style: a.style.into(),
        width: a.width,
        height: a.height,
        fit: None,
        color: a.color.and_then(|c| c.depth()),
        palette: a.palette,
        target: a.color_target.into(),
        chars: a.chars,
        dither: a.dither.map(Into::into),
        adjust: Adjust {
            brightness: a.brightness,
            contrast: a.contrast,
            gamma: a.gamma,
            saturation: a.saturation,
            invert: a.invert,
        },
        background: a.background,
        cell_aspect: a.cell_aspect,
        font_size: a.font_size,
        edge_threshold: a.edge_threshold,
        overwrite: a.force,
    }
}

fn render(a: RenderArgs) -> Result<(), output::Failure> {
    let json = a.json;
    let plan = form(a).plan(&terminal())?;
    let outcome = files::render_with(&Disk, &Disk, &plan)?;
    if let Some(bytes) = &outcome.stdout {
        let mut out = std::io::stdout().lock();
        out.write_all(bytes).map_err(output::Failure::from_io)?;
        out.flush().map_err(output::Failure::from_io)?;
        return Ok(());
    }
    if json {
        output::lines(&[output::json(&outcome)])
    } else {
        output::lines(&report::rendered(&outcome))
    }
}
