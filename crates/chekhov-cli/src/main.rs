use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chekhov_core::{check, slug, split, write_project, Project};

const USAGE: &str = "Chekhov: a story planner that checks your continuity

Usage:
  chekhov check [FOLDER]         Check a story (default: the current folder)
  chekhov import FILE [FOLDER]   Split a .md or .txt manuscript into a new story
  chekhov --version
  chekhov --help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check"] => run_check(Path::new(".")),
        ["check", folder] => run_check(Path::new(folder)),
        ["import", file] => run_import(Path::new(file), None),
        ["import", file, folder] => run_import(Path::new(file), Some(Path::new(folder))),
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

/// Reads the manuscript and writes a new project; the original is not changed.
fn run_import(file: &Path, folder: Option<&Path>) -> ExitCode {
    let source = match std::fs::read_to_string(file) {
        Ok(source) => source,
        Err(e) => {
            let hint = if e.kind() == io::ErrorKind::InvalidData {
                "not a text file. Save it as plain text (UTF-8) or Markdown first".to_string()
            } else {
                e.to_string()
            };
            eprintln!("chekhov: {}: {hint}", file.display());
            return ExitCode::from(2);
        }
    };
    let manuscript = split(&source);
    if manuscript.scenes.is_empty() {
        eprintln!("chekhov: {}: there's no text to import", file.display());
        return ExitCode::from(2);
    }

    let stem = file.file_stem().and_then(|s| s.to_str()).unwrap_or("story");
    let title = manuscript.title.clone().unwrap_or_else(|| stem.to_string());
    // By default the new folder goes in the current one, named after the story.
    let folder = folder.map_or_else(|| PathBuf::from(slug(&title)), Path::to_path_buf);

    if let Err(e) = write_project(&manuscript, &title, &folder) {
        eprintln!("chekhov: {}: {e}", folder.display());
        return ExitCode::from(2);
    }

    println!(
        "Imported \"{title}\" into {} ({} scenes):",
        folder.display(),
        manuscript.scenes.len()
    );
    let mut out = io::stdout().lock();
    for (i, scene) in manuscript.scenes.iter().enumerate() {
        let words = scene.text.split_whitespace().count();
        if writeln!(out, "  {:>3}. {} ({words} words)", i + 1, scene.title).is_err() {
            break;
        }
    }
    ExitCode::SUCCESS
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
    let (dismissed, findings): (Vec<_>, Vec<_>) = check(&project)
        .into_iter()
        .partition(|f| project.dismissed.contains(&f.id));
    // A closed pipe (e.g. `| head`) is not worth reporting.
    let _ = report(
        &mut io::stdout().lock(),
        &project,
        &findings,
        dismissed.len(),
    );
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
    dismissed: usize,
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
        0 => writeln!(out, "\nNo continuity problems found.")?,
        1 => writeln!(out, "\n1 thing to look at.")?,
        n => writeln!(out, "\n{n} things to look at.")?,
    }
    if dismissed > 0 {
        writeln!(out, "({dismissed} dismissed, listed in dismissed.txt.)")?;
    }
    Ok(())
}
