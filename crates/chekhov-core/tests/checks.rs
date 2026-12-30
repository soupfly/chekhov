use std::fs;
use std::path::{Path, PathBuf};

use chekhov_core::{check, export, set_dismissed, split, write_project, Format, Project};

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

const OLD_TOM: (&str, &str) = (
    "characters/old-tom.md",
    "---\nname: Old Tom\naliases: [Tom, Grandpa]\n---\n",
);

#[test]
fn an_alias_is_the_same_person() {
    let root = project(
        "alias",
        &[
            OLD_TOM,
            ("places/a.md", "---\ntravel:\n  b: 5 days\n---\n"),
            ("places/b.md", ""),
            (
                "scenes/1.md",
                "---\nwhen: day 1\nplace: a\npov: tom\n---\n@Grandpa learns [[x]]\n",
            ),
            (
                "scenes/2.md",
                "---\nwhen: day 2\nplace: b\npresent: [Old Tom, Grandpa]\n---\n@Tom acts-on [[x]]\n",
            ),
        ],
    );
    assert_eq!(ids(&root), ["journey:1:2:old tom"]);
    let story = Project::load(&root).unwrap();
    assert_eq!(story.scenes[1].present, ["Old Tom"]);
}

#[test]
fn capitals_do_not_split_a_fact_or_setup() {
    let root = project(
        "capitals",
        &[
            ("scenes/1.md", "@Ann learns [[Secret]]\n@plants [[gun]]\n"),
            (
                "scenes/2.md",
                "@ann acts-on [[secret]]\n@pays-off [[Gun]]\n",
            ),
        ],
    );
    assert!(ids(&root).is_empty(), "{:?}", ids(&root));
}

#[test]
fn a_misspelling_in_a_tag_is_pointed_out() {
    let root = project(
        "slips",
        &[
            OLD_TOM,
            (
                "scenes/1.md",
                "@[[Old Tom]] learns [[well-key]]\n@[[Old Tom]] learns [[chapter-1]]\n",
            ),
            (
                "scenes/2.md",
                "@[[Old Tmo]] learns [[well-kye]]\n@[[Old Tom]] learns [[chapter-2]]\n",
            ),
        ],
    );
    assert_eq!(ids(&root), ["typo:fact:well-kye", "typo:who:old tmo"]);
}

#[test]
fn the_spoiler_safe_wiki_does_not_see_through_an_alias() {
    let root = project(
        "disguise",
        &[
            (
                "characters/mara.md",
                "---\nname: Mara\naliases: [The Stranger]\n---\n",
            ),
            ("scenes/1.md", "---\npresent: [Mara]\n---\n"),
            (
                "scenes/2.md",
                "---\npresent: [The Stranger]\n---\n@[[The Stranger]] has [[scar: left cheek]]\n",
            ),
        ],
    );
    let story = Project::load(&root).unwrap();
    let to = root.join("wiki.html");
    export(&story, Format::Wiki, &to, 1).unwrap();
    let wiki = fs::read_to_string(to).unwrap();
    assert!(wiki.contains("In scenes 1<"), "{wiki}");
    assert!(!wiki.contains("left cheek"), "{wiki}");
}
