use std::fs;
use std::path::{Path, PathBuf};

use chekhov_core::{check, set_dismissed, split, write_project, Project};

/// Writes a throwaway project and returns its folder.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("project.toml"), "format_version = 1\n").unwrap();
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    root
}

fn ids(root: &Path) -> Vec<String> {
    let project = Project::load(root).unwrap();
    check(&project).into_iter().map(|f| f.id).collect()
}

#[test]
fn demo_novel_finds_exactly_the_planted_mistakes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/demo-novel");
    let project = Project::load(&root).unwrap();
    assert!(project.problems.is_empty(), "{:?}", project.problems);
    assert_eq!(
        ids(&root),
        [
            "unpaid:silver-whistle",
            "leak:04-the-ferry:jonah:well-key",
            "journey:04-the-ferry:05-the-woman-at-the-shrine:ines",
            "missing:ferry-warning",
        ]
    );
}

#[test]
fn untagged_undated_scenes_cause_no_warnings() {
    let root = project(
        "untagged",
        &[
            ("scenes/1.md", "---\nplace: a\npov: Ann\n---\nText\n"),
            ("scenes/2.md", "---\nplace: b\npov: Ann\n---\nText\n"),
            ("places/a.md", "---\ntravel:\n  b: 5 days\n---\n"),
        ],
    );
    assert!(ids(&root).is_empty());
}

#[test]
fn learning_and_acting_in_one_scene_is_fine_in_either_order() {
    let root = project(
        "same-scene",
        &[("scenes/1.md", "@Ann acts-on [[x]]\n@ann learns [[x]]\n")],
    );
    assert!(ids(&root).is_empty());
}

#[test]
fn relative_times_decide_story_order() {
    let root = project(
        "relative",
        &[
            (
                "scenes/1.md",
                "---\nwhen: day 10\n---\n@Ann acts-on [[x]]\n",
            ),
            (
                "scenes/2.md",
                "---\nwhen: 1 week before 1\n---\n@Ann learns [[x]]\n",
            ),
        ],
    );
    assert!(ids(&root).is_empty());
}

#[test]
fn unreadable_tags_and_times_are_reported() {
    let root = project(
        "unreadable",
        &[(
            "scenes/1.md",
            "---\nwhen: someday\n---\n\n@Ann knowz [[x]]\n",
        )],
    );
    let project = Project::load(&root).unwrap();
    let messages: Vec<&str> = project
        .problems
        .iter()
        .map(|p| p.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "line 5: can't read the tag \"@Ann knowz [[x]]\"",
            "can't work out the time \"someday\"",
        ]
    );
}

#[test]
fn a_folder_without_a_project_file_is_an_error() {
    assert!(Project::load(Path::new(env!("CARGO_TARGET_TMPDIR"))).is_err());
}

#[test]
fn an_imported_manuscript_loads_and_is_never_overwritten() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("imported");
    let _ = fs::remove_dir_all(&root);
    let manuscript = split("## The \"Ferry\": night\n\nA.\n\n***\n\nB.\n");

    write_project(&manuscript, "My Book", &root).unwrap();
    let project = Project::load(&root).unwrap();
    assert_eq!(project.title, "My Book");
    let titles: Vec<&str> = project.scenes.iter().map(|s| s.title.as_str()).collect();
    assert_eq!(
        titles,
        ["The \"Ferry\": night", "The \"Ferry\": night, part 2"]
    );
    assert!(project.problems.is_empty());
    assert!(check(&project).is_empty());

    assert!(write_project(&manuscript, "My Book", &root).is_err());
}

#[test]
fn dismissals_are_remembered_and_can_be_undone() {
    let root = project(
        "dismiss",
        &[("scenes/1.md", "@plants [[a]]\n@plants [[b]]\n")],
    );
    let file = root.join("dismissed.txt");
    fs::write(&file, "# my note\n").unwrap();

    set_dismissed(&root, "unpaid:a", true).unwrap();
    set_dismissed(&root, "unpaid:a", true).unwrap();
    let loaded = Project::load(&root).unwrap();
    assert_eq!(loaded.dismissed.len(), 1);
    assert!(loaded.dismissed.contains("unpaid:a"));
    // The checks still see everything; hiding is up to whoever shows them.
    assert_eq!(check(&loaded).len(), 2);

    set_dismissed(&root, "unpaid:a", false).unwrap();
    assert!(Project::load(&root).unwrap().dismissed.is_empty());
    assert_eq!(fs::read_to_string(file).unwrap(), "# my note\n");
}
