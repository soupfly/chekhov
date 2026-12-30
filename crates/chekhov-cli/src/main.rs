use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chekhov_core::{
    check, export, import_csv, import_notes, import_scrivener, rename_character, rename_fact, slug,
    split, take_snapshot, write_project, Capture, Folder, Format, Project, TextFile,
};

const USAGE: &str = "Chekhov: a story planner that checks your continuity

Usage:
  chekhov check [FOLDER]         Check a story (default: the current folder)
  chekhov import FILE [FOLDER]   Split a .md or .txt manuscript into a new story,
                                 or bring in a Scrivener .scriv project
  chekhov add KIND FROM [FOLDER] Add characters, places or items from a .csv file
                                 or a folder of notes
  chekhov export FORMAT FOLDER [TO]
                                 markdown, docx, fountain, outline, board, share,
                                 wiki, scrivener or obsidian
  chekhov rename KIND OLD NEW [FOLDER]
                                 Rename a character or a fact everywhere
  chekhov snapshot NAME [FOLDER] Save a copy of the whole story as it is now
  chekhov backups SCENE [FOLDER] List the earlier versions of a scene
  chekhov restore SCENE NUMBER [FOLDER]
                                 Put one of those versions back
  chekhov capture [FOLDER]       Collect ideas from your phone (Ctrl+C to stop)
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
        ["add", kind, from] => run(add(kind, Path::new(from), Path::new("."))),
        ["add", kind, from, folder] => run(add(kind, Path::new(from), Path::new(folder))),
        ["export", format, folder] => run(run_export(format, Path::new(folder), None)),
        ["export", format, folder, to] => {
            run(run_export(format, Path::new(folder), Some(Path::new(to))))
        }
        ["rename", kind, old, new] => run(rename(kind, old, new, Path::new("."))),
        ["rename", kind, old, new, folder] => run(rename(kind, old, new, Path::new(folder))),
        ["snapshot", name] => run(snapshot(name, Path::new("."))),
        ["snapshot", name, folder] => run(snapshot(name, Path::new(folder))),
        ["backups", scene] => run(backups(scene, Path::new("."))),
        ["backups", scene, folder] => run(backups(scene, Path::new(folder))),
        ["restore", scene, number] => run(restore(scene, number, Path::new("."))),
        ["restore", scene, number, folder] => run(restore(scene, number, Path::new(folder))),
        ["capture"] => run(capture(Path::new("."))),
        ["capture", folder] => run(capture(Path::new(folder))),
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

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

fn run(result: Result) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("chekhov: {e}");
            ExitCode::from(2)
        }
    }
}

fn add(kind: &str, from: &Path, story: &Path) -> Result {
    let folder = match kind {
        "scenes" => Folder::Scenes,
        "characters" => Folder::Characters,
        "places" => Folder::Places,
        "items" => Folder::Items,
        _ => return Err("the kind is scenes, characters, places or items".into()),
    };
    Project::load(story)?;
    let added = if from.is_dir() {
        import_notes(story, from, folder)?
    } else {
        import_csv(story, &std::fs::read_to_string(from)?, folder)?
    };
    println!("Added {added} {kind}.");
    Ok(())
}

fn run_export(format: &str, story: &Path, to: Option<&Path>) -> Result {
    let Some(format) = Format::ALL.into_iter().find(|f| f.word() == format) else {
        let words: Vec<&str> = Format::ALL.iter().map(|f| f.word()).collect();
        return Err(format!("the format is one of: {}", words.join(", ")).into());
    };
    let project = Project::load(story)?;
    let to = to.map_or_else(
        || PathBuf::from(format.file_name(&slug(&project.title))),
        Path::to_path_buf,
    );
    export(&project, format, &to, usize::MAX).map_err(|e| format!("{}: {e}", to.display()))?;
    println!("Made {}", to.display());
    Ok(())
}

fn rename(kind: &str, old: &str, new: &str, story: &Path) -> Result {
    let done = match kind {
        "character" => rename_character(story, old, new)?,
        "fact" => rename_fact(story, old, new)?,
        _ => return Err("the kind is character or fact".into()),
    };
    println!(
        "Renamed in {} files. A snapshot was saved first: \"{}\".",
        done.files, done.snapshot
    );
    Ok(())
}

fn snapshot(name: &str, story: &Path) -> Result {
    Project::load(story)?;
    take_snapshot(story, name)?;
    println!("Saved a snapshot called \"{name}\".");
    Ok(())
}

fn backups(scene: &str, story: &Path) -> Result {
    let (file, _) = TextFile::scene(story, scene)?;
    let copies = file.backups();
    if copies.is_empty() {
        println!("There are no earlier versions of {scene} yet.");
    }
    for (n, path) in copies.iter().enumerate() {
        let text = std::fs::read_to_string(path)?;
        let words = chekhov_core::word_count(chekhov_core::body(&text));
        let age = path
            .metadata()?
            .modified()?
            .elapsed()
            .map_or(0, |d| d.as_secs() / 60);
        println!("{:>3}. {words} words, saved {age} minutes ago", n + 1);
    }
    Ok(())
}

fn restore(scene: &str, number: &str, story: &Path) -> Result {
    let (mut file, current) = TextFile::scene(story, scene)?;
    let copies = file.backups();
    let copy = number
        .parse::<usize>()
        .ok()
        .and_then(|n| copies.get(n.checked_sub(1)?))
        .ok_or("no such version; see `chekhov backups`")?;
    let text = std::fs::read_to_string(copy)?;
    // What is there now is kept as a version too.
    file.keep_copy(&current)?;
    file.save(&text)?;
    println!("Restored {scene}.");
    Ok(())
}

fn capture(story: &Path) -> Result {
    Project::load(story)?;
    let capture = Capture::start(story, 8787).or_else(|_| Capture::start(story, 0))?;
    println!(
        "On your phone, on the same Wi-Fi, open:\n\n  {}\n",
        capture.address
    );
    println!("Ideas are added to ideas.md. Press Ctrl+C to stop.");
    capture.wait();
    Ok(())
}

/// Reads the manuscript and writes a new project; the original is not changed.
fn run_import(file: &Path, folder: Option<&Path>) -> ExitCode {
    if file.extension().is_some_and(|e| e == "scriv") {
        let name = file.file_stem().and_then(|s| s.to_str()).unwrap_or("story");
        let to = folder.map_or_else(|| PathBuf::from(slug(name)), Path::to_path_buf);
        return run(import_scrivener(file, &to)
            .map(|n| println!("Brought {n} pages into {}", to.display()))
            .map_err(Into::into));
    }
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
