use std::io::{self, IsTerminal};

use rucco::{core, types};
use rustyline::error::ReadlineError;

fn repl() -> anyhow::Result<()> {
    let mut rl = rustyline::DefaultEditor::new()?;
    let interactive = io::stdin().is_terminal();
    let history_file = if interactive {
        let xdg_dirs = xdg::BaseDirectories::with_prefix("rucco");
        match xdg_dirs.place_config_file("history.txt") {
            Ok(path) => {
                if let Err(err) = rl.load_history(&path) {
                    if !matches!(&err, ReadlineError::Io(e) if e.kind() == io::ErrorKind::NotFound)
                    {
                        eprintln!("Could not load history from {}: {err}", path.display());
                    }
                }
                Some(path)
            }
            Err(err) => {
                eprintln!("Could not set up history: {err}");
                None
            }
        }
    } else {
        None
    };

    let mut env = core::RuccoEnv::new();
    let mut pending = String::new();

    let result = loop {
        let prompt = if !interactive {
            ""
        } else if pending.is_empty() {
            "rucco> "
        } else {
            "....> "
        };
        match rl.readline(prompt) {
            Ok(line) => {
                if !pending.is_empty() {
                    pending.push('\n');
                }
                pending.push_str(&line);
                // Each submission is self-contained; discard intermediate expressions afterward.
                match core::rep(&pending, &mut env, &mut types::RuccoArena::default()) {
                    Ok(output) => println!("{output}"),
                    Err(err) => match err.downcast_ref::<types::RuccoReaderErr>() {
                        Some(types::RuccoReaderErr::UnexpectedEof) => continue,
                        _ if err.is::<types::RuccoReplErr>() => {
                            pending.clear();
                            continue;
                        }
                        _ => eprintln!("{err}"),
                    },
                }
                if history_file.is_some() {
                    if let Err(err) = rl.add_history_entry(pending.as_str()) {
                        eprintln!("Could not add history entry: {err}");
                    }
                }
                pending.clear();
            }
            Err(ReadlineError::Interrupted) if !pending.is_empty() => pending.clear(),
            Err(ReadlineError::Interrupted) => break Ok(()),
            Err(ReadlineError::Eof) if pending.is_empty() => break Ok(()),
            Err(ReadlineError::Eof) => break Err(types::RuccoReaderErr::UnexpectedEof.into()),
            Err(err) => break Err(err.into()),
        }
    };

    if let Some(path) = history_file {
        if let Err(err) = rl.save_history(&path) {
            eprintln!("Could not save history to {}: {err}", path.display());
        }
    }
    result
}

fn main() -> anyhow::Result<()> {
    repl()
}
