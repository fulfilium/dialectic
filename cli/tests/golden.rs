//! The golden run: every command of `examples/heat_pump.console`, run in order against a scratch store, prints what
//! the example shows, so that the worked example cannot drift from the tool and the order of its writes is checked.
//!
//! A line that begins with `$ ` is a command, and a line that ends with ` \` goes on to the next. A command written
//! `$ NAME=$(dialectic ...)` keeps what it prints, the name of its object, and a later word `$NAME` stands for it, as
//! in a shell. The lines after a
//! command, up to the next command, a comment or a blank line, are its output. A command with no output shown must
//! succeed, and its output is not compared, because a write prints the name of its new object and each new store has a
//! new genesis. Words are split at spaces, and double quotes group words.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

/// One command of the example, with the line it starts on and the output the example shows for it.
struct Step {
    line: usize,
    command: String,
    shown: Vec<String>,
}

fn steps(text: &str) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut continued = false;
    let mut output = false;
    for (index, line) in text.lines().enumerate() {
        let (body, more) = match line.strip_suffix(" \\") {
            Some(body) => (body, true),
            None => (line, false),
        };
        if continued {
            let step = steps.last_mut().expect("a continued line follows a command");
            step.command.push(' ');
            step.command.push_str(body.trim());
        } else if let Some(command) = body.strip_prefix("$ ") {
            steps.push(Step { line: index + 1, command: command.to_owned(), shown: Vec::new() });
            output = true;
        } else if line.is_empty() || line.starts_with('#') {
            output = false;
        } else {
            assert!(output, "line {}: output that follows no command", index + 1);
            steps.last_mut().expect("output follows a command").shown.push(line.to_owned());
        }
        continued = more;
    }
    steps
}

fn words(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut started = false;
    for c in command.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            ' ' if !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    assert!(!quoted, "an unclosed quote in {command:?}");
    if started {
        words.push(word);
    }
    words
}

/// The example's numbers are the design note's: a change to any rule that moves them shows here first.
#[test]
fn the_heat_pump_example_prints_its_golden_output() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let example = std::fs::read_to_string(root.join("examples/heat_pump.console")).expect("the example");
    let steps = steps(&example);
    let dir = std::env::temp_dir().join(format!("dialectic-golden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a fresh directory");
    // The film that a run of the example made.
    std::fs::copy(root.join("examples/one-night.webm"), dir.join("one-night.webm")).expect("the example's film");
    let mut kept = BTreeMap::new();
    for step in &steps {
        let (name, command) = match step.command.split_once("=$(") {
            Some((name, command)) => (Some(name), command.strip_suffix(')').expect("a closed $(")),
            None => (None, step.command.as_str()),
        };
        let argv: Vec<String> = words(command)
            .into_iter()
            .map(|word| match word.strip_prefix('$') {
                Some(of) => {
                    kept.get(of).cloned().unwrap_or_else(|| panic!("line {}: no command kept ${of}", step.line))
                }
                None => word,
            })
            .collect();
        assert_eq!(argv[0], "dialectic", "line {}: the example runs only dialectic", step.line);
        let out = Command::new(env!("CARGO_BIN_EXE_dialectic"))
            .args(&argv[1..])
            .current_dir(&dir)
            .output()
            .expect("the binary runs");
        let printed = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        if let Some(name) = name {
            kept.insert(name, String::from_utf8_lossy(&out.stdout).trim().to_owned());
        }
        if step.shown.is_empty() {
            assert!(out.status.success(), "line {}: `{}` failed:\n{printed}", step.line, step.command);
        } else {
            assert_eq!(
                printed.trim_end().lines().collect::<Vec<_>>(),
                step.shown,
                "line {}: `{}`; if the change is meant, write the new output into examples/heat_pump.console",
                step.line,
                step.command
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
