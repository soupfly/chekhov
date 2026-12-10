use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use chekhov_core::{check, Project};

const USAGE: &str = "Chekhov: a story planner that checks your continuity

Usage:
  chekhov check [FOLDER]   Check a story (default: the current folder)
  chekhov --version
  chekhov --help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check"] => run_check(Path::new(".")),
        ["check", folder] => run_check(Path::new(folder)),
        ["--version" | "-V"] => {
            println!("chekhov {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--help" | "-h"] => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// Exit code 0: nothing found. 1: something to look at. 2: couldn't read the story.
fn run_check(folder: &Path) -> ExitCode {
    let project = match Project::load(folder) {
        Ok(project) => project,
        Err(e) => {
            eprintln!("chekhov: {e}");
            return ExitCode::from(2);
        }
    };
    let findings = check(&project);
    // A closed pipe (e.g. `| head`) is not worth reporting.
    let _ = report(&mut io::stdout().lock(), &project, &findings);
    if findings.is_empty() && project.problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn report(
    out: &mut impl Write,
    project: &Project,
    findings: &[chekhov_core::Finding],
) -> io::Result<()> {
    writeln!(out, "{} ({} scenes)", project.title, project.scenes.len())?;

    for finding in findings {
        let scene = &project.scenes[finding.scene];
        writeln!(out, "\nScene {}, {}", finding.scene + 1, scene.title)?;
        writeln!(out, "  {}: {}", finding.kind.label(), finding.message)?;
    }

    if !project.problems.is_empty() {
        writeln!(out, "\nCouldn't understand:")?;
        for problem in &project.problems {
            writeln!(out, "  {}: {}", problem.file, problem.message)?;
        }
    }

    match findings.len() {
        0 => writeln!(out, "\nNo continuity problems found."),
        1 => writeln!(out, "\n1 thing to look at."),
        n => writeln!(out, "\n{n} things to look at."),
    }
}
