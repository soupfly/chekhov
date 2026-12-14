use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};

use chekhov_core::analysis::{self, Mind, Subject};
use chekhov_core::*;

fn folder(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&root);
    root
}

fn story(name: &str, settings: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = folder(name);
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("project.toml"),
        format!("format_version = 1\ntitle = \"Test\"\n{settings}"),
    )
    .unwrap();
    for (path, text) in files {
        write(&root, path, text);
    }
    root
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

fn ids(root: &Path) -> Vec<String> {
    check(&Project::load(root).unwrap())
        .into_iter()
        .map(|f| f.id)
        .collect()
}

#[test]
fn dates_lifetimes_and_being_in_two_places() {
    let root = story(
        "dates",
        "",
        &[
            (
                "scenes/1.md",
                "---\nwhen: 1850-05-01 12:00\nplace: a\npresent: [Ann]\n---\n",
            ),
            (
                "scenes/2.md",
                "---\nwhen: 1850-05-01 12:00\nplace: b\npresent: [Ann]\n---\n",
            ),
            (
                "scenes/3.md",
                "---\nwhen: 1790-01-01\npresent: [Ann]\n---\n",
            ),
            (
                "scenes/4.md",
                "---\nwhen: 1900-01-01\npresent: [Annie]\n---\n",
            ),
            (
                "characters/ann.md",
                "---\nname: Ann\naliases: [Annie]\nborn: 1820-01-01\ndied: 1880-01-01\n---\n",
            ),
        ],
    );
    assert_eq!(
        ids(&root),
        ["twice:1:2:ann", "unborn:3:ann", "dead:4:annie"]
    );
}

#[test]
fn a_changed_description_is_a_clash_unless_meant() {
    let root = story(
        "traits",
        "",
        &[
            (
                "characters/ann.md",
                "---\nname: Ann\ntraits:\n  eyes: green\n---\n",
            ),
            ("scenes/1.md", "@Ann has [[eyes: Green]]\n"),
            ("scenes/2.md", "@Ann has [[eyes: brown]]\n"),
            ("scenes/3.md", "@Ann now [[eyes: blind]]\n"),
            ("scenes/4.md", "@Ann has [[eyes: blind]]\n"),
        ],
    );
    assert_eq!(ids(&root), ["trait:2:ann:eyes"]);
    let project = Project::load(&root).unwrap();
    assert_eq!(
        analysis::traits_at(&project, "Ann", 3),
        [("eyes".to_string(), "blind".to_string())]
    );
}

#[test]
fn pattern_checks_only_run_when_switched_on() {
    let files = [
        ("characters/jonah.md", "---\nname: Jonah\n---\n"),
        ("characters/mara.md", "---\nname: Mara\n---\n"),
        (
            "scenes/1.md",
            "---\npresent: [Mara]\n---\nMara saw Jonah. Then Jonha left.\n",
        ),
    ];
    assert!(ids(&story("patterns-off", "", &files)).is_empty());
    let root = story("patterns-on", "pattern_checks = true\n", &files);
    assert_eq!(ids(&root), ["spelling:jonha", "unlisted:1:jonah"]);
}

#[test]
fn interactive_stories_check_their_choices() {
    let root = folder("interactive");
    new_story(&root, "Doors", Template::Interactive).unwrap();
    assert!(ids(&root).is_empty());
    write(
        &root,
        "scenes/001-the-door.md",
        "---\nchoices: [002-go-in, nowhere]\n---\n",
    );
    assert_eq!(
        ids(&root),
        ["choice:001-the-door:nowhere", "unreachable:003-walk-away"]
    );
}

#[test]
fn every_template_and_the_sample_load_cleanly() {
    for template in Template::ALL {
        let root = folder(&format!("template-{}", template.label().replace(' ', "-")));
        new_story(&root, "New", template).unwrap();
        let project = Project::load(&root).unwrap();
        assert!(project.problems.is_empty(), "{:?}", project.problems);
        // Never writes over a story that is already there.
        assert!(new_story(&root, "New", template).is_err());
    }
    let root = folder("sample");
    write_demo(&root).unwrap();
    assert_eq!(ids(&root).len(), 4);
}

#[test]
fn knowledge_follows_story_order_but_the_reader_follows_the_page() {
    let root = folder("knowledge");
    write_demo(&root).unwrap();
    let project = Project::load(&root).unwrap();
    assert!(analysis::facts(&project).contains(&"well-key".to_string()));
    let rows = analysis::knowledge(&project, "well-key");
    assert_eq!(rows[0].who, "reader");
    assert_eq!(rows[0].cells[0].mind, Mind::Knows);
    let jonah = rows.iter().find(|r| r.who == "Jonah").unwrap();
    // Scene 4 is the planted leak.
    assert!(jonah.cells[3].leak);
    assert_eq!(jonah.cells[6].mind, Mind::Knows);

    let mine = analysis::knowledge_at(&project, "Mara", 0);
    assert!(mine.contains(&("well-key".to_string(), Mind::Knows)));
    assert!(!analysis::ripple(&project, Subject::Fact("well-key")).is_empty());
    assert!(!analysis::ripple(&project, Subject::Scene(0)).is_empty());
    assert!(!analysis::setups(&project).is_empty());
}

#[test]
fn threads_beats_relationships_and_filters() {
    let mut files: Vec<(String, String)> = (1..=12)
        .map(|n| (format!("scenes/{n:02}.md"), "word word\n".to_string()))
        .collect();
    files[0].1 = "---\nthreads: [love, war]\npov: Ann\ntension: 3\n---\nword word\n@Ann feels [[Bo: trust]]\n@Ann arc [[hopeful]]\n".into();
    files[6].1 = "---\nbeat: Midpoint\n---\nword word\n@Ann feels [[Bo: doubt]]\n".into();
    files[11].1 = "---\nthreads: [love]\nlabels: [ending]\nstatus: draft\n---\nword word\n".into();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let project = Project::load(&story("shape", "", &files)).unwrap();

    let threads = analysis::threads(&project);
    assert_eq!(threads[0].name, "love");
    assert!(threads[0].notes[0].starts_with("Not seen for 10 scenes"));
    assert!(threads[1].notes.iter().any(|n| n.contains("dropped")));

    let three = &analysis::structures()[0];
    let midpoint = analysis::beats(&project, three)
        .into_iter()
        .find(|b| b.name == "Midpoint")
        .unwrap();
    assert_eq!((midpoint.scene, midpoint.actual), (Some(6), Some(50)));
    assert_eq!(
        analysis::custom_structure("# mine\nStart = 0%\nEnd=100")
            .unwrap()
            .beats
            .len(),
        2
    );

    assert_eq!(analysis::relationships_at(&project, 0)[0].feeling, "trust");
    assert_eq!(analysis::relationships_at(&project, 11)[0].feeling, "doubt");
    assert_eq!(
        analysis::arc_steps(&project, "Ann"),
        [(0, "hopeful".into())]
    );
    assert_eq!(analysis::level(&project.scenes[0], "tension"), Some(3.0));

    let last = &project.scenes[11];
    assert!(analysis::matches(
        last,
        "label:ending status:draft thread:love"
    ));
    assert!(!analysis::matches(last, "pov:ann"));
    assert!(analysis::matches(&project.scenes[0], "pov:ann"));
}

#[test]
fn links_search_ideas_and_the_revision_list() {
    let root = story(
        "notebook",
        "",
        &[
            (
                "scenes/1.md",
                "---\ntitle: Market\n---\n[[Old Tom]] sells the [[compass|thing]].\nTODO: longer\n@plants [[x]]\n",
            ),
            (
                "characters/old-tom.md",
                "---\nname: Old Tom\n---\nOwns the [[Compass]].\n",
            ),
            ("items/compass.md", "---\nname: Compass\n---\n"),
        ],
    );
    let project = Project::load(&root).unwrap();
    let compass = project.resolve_link("compass").unwrap();
    assert_eq!(compass.folder, Folder::Items);
    let from: Vec<String> = project
        .backlinks(&compass)
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(from, ["Market", "Old Tom"]);
    assert_eq!(search(&project, "COMPASS", 10).len(), 3);
    assert_eq!(search(&project, "COMPASS", 2).len(), 2);

    add_idea(&root, "A  second\nferry").unwrap();
    add_idea(&root, "Another").unwrap();
    assert_eq!(ideas(&root), ["A second ferry", "Another"]);
    remove_idea(&root, "A second ferry").unwrap();
    assert_eq!(ideas(&root), ["Another"]);

    save_filter(&root, "Drafts", "status:draft").unwrap();
    assert_eq!(
        saved_filters(&root),
        [("Drafts".to_string(), "status:draft".to_string())]
    );
    save_filter(&root, "Drafts", "").unwrap();
    assert!(saved_filters(&root).is_empty());

    assert_eq!(
        import_comments(&root, "- [1] Loved it\nnoise\n").unwrap(),
        1
    );
    set_reason(&root, "unpaid:x", "sequel").unwrap();
    let project = Project::load(&root).unwrap();
    assert_eq!(project.reasons["unpaid:x"], "sequel");
    // Dismissing again keeps the reason.
    set_dismissed(&root, "unpaid:x", true).unwrap();
    assert_eq!(Project::load(&root).unwrap().reasons["unpaid:x"], "sequel");
    let tasks: Vec<&str> = revision_list(&project, &check(&project))
        .iter()
        .map(|t| t.source)
        .collect();
    assert_eq!(tasks, ["Note to self", "Reader comment"]);

    set_setting(&root, "pattern_checks", "true").unwrap();
    assert!(Project::load(&root).unwrap().settings.pattern_checks);
    set_setting(&root, "pattern_checks", "").unwrap();
    assert!(!Project::load(&root).unwrap().settings.pattern_checks);
}

#[test]
fn books_in_a_series_share_pages() {
    let series = folder("series-bible");
    let book = story(
        "series-book",
        "series = \"../series-bible\"\n",
        &[
            ("characters/ann.md", "---\nname: Ann\n---\n"),
            ("scenes/1.md", "---\npresent: [Ann]\n---\n"),
        ],
    );
    fs::create_dir_all(&series).unwrap();
    let project = Project::load(&book).unwrap();
    let ann = project.resolve_link("Ann").unwrap();
    share_with_series(&project, &ann, &series).unwrap();
    let project = Project::load(&book).unwrap();
    assert_eq!(
        project.characters[0].shared.as_deref(),
        Some(book.join("../series-bible").as_path())
    );
    // A branch still finds the series.
    let branch = create_branch(&book, "what if").unwrap();
    assert_eq!(Project::load(&branch.story).unwrap().characters.len(), 1);
}

#[test]
fn snapshots_can_be_compared_and_restored() {
    let root = story("snapshots", "", &[("scenes/1.md", "one\n")]);
    let first = take_snapshot(&root, "First draft").unwrap();
    write(&root, "scenes/1.md", "changed\n");
    write(&root, "scenes/2.md", "new\n");

    let found: Vec<(String, ChangeKind)> = changes(&first.folder, &root)
        .unwrap()
        .into_iter()
        .map(|c| (c.path, c.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("scenes/1.md".into(), ChangeKind::Changed),
            ("scenes/2.md".into(), ChangeKind::Added),
        ]
    );
    assert_eq!(
        line_diff(&first.folder, &root, "scenes/1.md"),
        [('-', "one".into()), ('+', "changed".into())]
    );

    restore_snapshot(&root, &first).unwrap();
    assert_eq!(read(&root, "scenes/1.md"), "one\n");
    assert!(!root.join("scenes/2.md").exists());
    // How it was just before is kept too.
    let all = snapshots(&root);
    assert_eq!(all.len(), 2);
    assert_eq!(read(&all[0].folder, "scenes/2.md"), "new\n");
}

#[test]
fn branches_merge_without_overwriting() {
    let root = story(
        "branches",
        "",
        &[("scenes/1.md", "one\n"), ("scenes/2.md", "two\n")],
    );
    let branch = create_branch(&root, "Mentor lives").unwrap();
    assert!(create_branch(&root, "mentor lives").is_err());
    write(&branch.story, "scenes/1.md", "branch one\n");
    write(&branch.story, "scenes/2.md", "branch two\n");
    write(&branch.story, "scenes/3.md", "three\n");
    write(&root, "scenes/2.md", "main two\n");

    let merge = merge_branch(&root, &branch).unwrap();
    assert_eq!(merge.applied, ["scenes/1.md", "scenes/3.md"]);
    assert_eq!(merge.conflicts, ["scenes/2.md"]);
    assert_eq!(read(&root, "scenes/1.md"), "branch one\n");
    assert_eq!(read(&root, "scenes/2.md"), "main two\n");
    // Kept, so the other version isn't lost.
    assert_eq!(branches(&root).len(), 1);
    discard_branch(&root, &branches(&root)[0]).unwrap();
    assert!(branches(&root).is_empty());
}

#[test]
fn every_export_leaves_out_tags_and_never_overwrites() {
    let root = story(
        "export",
        "",
        &[
            (
                "scenes/1.md",
                "---\ntitle: \"Salt & <sand>\"\nchapter: One\nsummary: A sale\nplace: market\n---\n\nShe met [[Old Tom|the man]].\n\n%% secret note\n@Mara learns [[hidden-fact]]\n",
            ),
            ("scenes/2.md", "---\ntitle: Later\nchapter: Two\n---\nEnd.\n"),
            ("characters/old-tom.md", "---\nname: Old Tom\n---\n"),
        ],
    );
    let project = Project::load(&root).unwrap();
    let out = folder("export-out");
    fs::create_dir_all(&out).unwrap();
    for format in Format::ALL {
        let to = out.join(format.file_name("book"));
        export(&project, format, &to, 1).unwrap();
        assert!(export(&project, format, &to, 1).is_err(), "{format:?}");
        if to.is_file() && format != Format::Word {
            let text = fs::read_to_string(&to).unwrap();
            assert!(!text.contains("secret note"), "{format:?}");
            assert!(!text.contains("@Mara"), "{format:?}");
        }
    }
    assert_eq!(
        read(&out, "book.md"),
        "# Test\n\n## One\n\nShe met the man.\n\n## Two\n\nEnd.\n\n"
    );
    assert!(read(&out, "book-for-readers.html").contains("Salt &amp; &lt;sand&gt;"));
    assert!(read(&out, "book-scrivener/01 One/001 Salt & -sand-.md").contains("the man"));
    // Obsidian links by file name.
    assert!(read(&out, "book-obsidian/scenes/1.md").contains("[[Old Tom|the man]]"));
}

#[test]
fn imports_spreadsheets_and_note_folders() {
    let root = story("bring", "", &[]);
    let csv = "Name,Born,Aliases,Notes\nAnn,day 1,Annie; An,Tall.\nAnn,,,again\nBo,,,\n";
    assert_eq!(import_csv(&root, csv, Folder::Characters).unwrap(), 2);
    let notes = folder("bring-notes");
    write(&notes, "The Mill.md", "Old and loud.\n");
    write(&notes, "x.md", "---\nname: Well\n---\nDeep.\n");
    assert_eq!(import_notes(&root, &notes, Folder::Places).unwrap(), 2);

    let project = Project::load(&root).unwrap();
    assert!(project.problems.is_empty(), "{:?}", project.problems);
    assert_eq!(project.characters[0].aliases, ["Annie", "An"]);
    assert_eq!(project.characters[0].born, Some(1));
    let names: Vec<&str> = project.places.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["The Mill", "Well"]);
}

#[test]
fn imports_a_scrivener_project() {
    let scriv = folder("My Novel.scriv");
    write(
        &scriv,
        "My Novel.scrivx",
        r#"<?xml version="1.0"?><ScrivenerProject><Binder>
<BinderItem UUID="A" Type="DraftFolder"><Title>Draft</Title><Children>
<BinderItem UUID="B" Type="Folder"><Title>Chapter 1</Title><Children>
<BinderItem UUID="C" Type="Text"><Title>Arrival &amp; after</Title></BinderItem>
</Children></BinderItem></Children></BinderItem>
<BinderItem UUID="D" Type="Folder"><Title>Characters</Title><Children>
<BinderItem UUID="E" Type="Text"><Title>Mara</Title></BinderItem>
</Children></BinderItem>
</Binder></ScrivenerProject>"#,
    );
    write(
        &scriv,
        "Files/Data/C/content.rtf",
        r"{\rtf1 She arrived.\par}",
    );
    let to = folder("from-scrivener");
    assert_eq!(import_scrivener(&scriv, &to).unwrap(), 2);
    let project = Project::load(&to).unwrap();
    assert_eq!(project.title, "My Novel");
    assert_eq!(project.scenes[0].title, "Arrival & after");
    assert_eq!(project.scenes[0].chapter.as_deref(), Some("Chapter 1"));
    assert_eq!(project.scenes[0].words, 2);
    assert_eq!(project.characters[0].name, "Mara");
}

#[test]
fn a_phone_can_add_an_idea_but_only_with_the_code() {
    let root = story("capture", "", &[]);
    let capture = Capture::start(&root, 0).unwrap();
    let rest = capture.address.split_once("//").unwrap().1;
    let (host, code) = rest.split_once('/').unwrap();
    let port = host.rsplit_once(':').unwrap().1;
    let send = |path: &str, body: &str| {
        let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        write!(
            stream,
            "POST /{path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut reply = String::new();
        stream.read_to_string(&mut reply).unwrap();
        reply
    };
    assert!(send("wrong", "idea=no").starts_with("HTTP/1.1 404"));
    assert!(send(code, "idea=A+ghost+ferry%21").starts_with("HTTP/1.1 200"));
    assert_eq!(ideas(&root), ["A ghost ferry!"]);
    drop(capture);
}

/// Loading and then saving a hand-edited file must not change a byte of it.
#[test]
fn hand_edited_files_survive_a_round_trip() {
    let odd = "\u{feff}---\r\n# my own comment\r\ntitle:    Spaced out   \r\nunknown: {a: b}\r\n\r\npresent:\r\n  - Ann\r\n---\r\n\r\n  Indented.\t\r\nNo newline at the end";
    let root = story("round-trip", "", &[("scenes/1.md", odd)]);
    let project = Project::load(&root).unwrap();
    assert_eq!(project.scenes[0].present, ["Ann"]);
    let (mut file, text) = TextFile::scene(&root, "1").unwrap();
    file.save(&text).unwrap();
    assert_eq!(read(&root, "scenes/1.md"), odd);
    // Writing back a field's existing value changes nothing either.
    let same = set_value(&text, "unknown", &value(&text, "unknown")).unwrap();
    assert!(same.contains("Indented.\t\r\nNo newline at the end"));
}

/// The success measure from the roadmap: a long novel loads and checks quickly.
#[test]
fn a_long_novel_is_quick_to_load_and_check() {
    let root = story(
        "long",
        "",
        &[("characters/ann.md", "---\nname: Ann\n---\n")],
    );
    let prose = "the salt road went on and on past the harbor. ".repeat(140);
    for n in 0..80 {
        write(
            &root,
            &format!("scenes/{n:03}.md"),
            &format!("---\nwhen: day {n}\npresent: [Ann]\nplace: a\n---\n{prose}\n@Ann learns [[f{n}]]\n@Ann acts-on [[f{n}]]\n"),
        );
    }
    let start = std::time::Instant::now();
    let project = Project::load(&root).unwrap();
    assert!(check(&project).is_empty());
    assert!(project.scenes.iter().map(|s| s.words).sum::<usize>() > 100_000);
    assert!(start.elapsed().as_secs() < 3, "{:?}", start.elapsed());
}

#[test]
fn an_imported_draft_can_be_told_who_is_in_each_scene() {
    let root = std::env::temp_dir().join(format!("chekhov-reverse-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    chekhov_core::write_demo(&root).unwrap();
    let project = chekhov_core::Project::load(&root).unwrap();
    let draft = "---\ntitle: New\npresent: [Ines]\n---\n\nThen Jonah met Ines and Old Tom.\n";
    assert_eq!(
        chekhov_core::unlisted_names(&project, draft),
        ["Jonah", "Old Tom"]
    );
    std::fs::remove_dir_all(root).unwrap();
}

/// Every file in a sample's `examples/` folder, as `scenes/01-x.md`.
fn files_under(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(root, &path, out);
        } else {
            out.push(
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
}

#[test]
fn every_sample_is_built_in_whole_and_loads() {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for sample in Sample::ALL {
        let source = examples.join(sample.source());
        let mut on_disk = Vec::new();
        files_under(&source, &source, &mut on_disk);
        // The Salt Road's answer sheet is for the tests, not the writer.
        on_disk.retain(|f| f != "EXPECTED.md");
        on_disk.sort();
        let mut built_in: Vec<String> = sample.files().iter().map(|(p, _)| p.to_string()).collect();
        built_in.sort();
        assert_eq!(
            built_in,
            on_disk,
            "{}: update the list in templates.rs",
            sample.label()
        );

        let root = folder(&format!("sample-{}", sample.folder()));
        write_sample(&root, sample).unwrap();
        let project = Project::load(&root).unwrap();
        assert!(
            project.problems.is_empty(),
            "{}: {:?}",
            sample.label(),
            project.problems
        );
        assert!(
            write_sample(&root, sample).is_err(),
            "never writes over a story"
        );
    }
}

#[test]
fn the_reference_samples_have_no_mistakes() {
    for sample in [Sample::SalvageRights, Sample::LowTide] {
        let root = folder(&format!("clean-{}", sample.folder()));
        write_sample(&root, sample).unwrap();
        assert_eq!(ids(&root), Vec::<String>::new(), "{}", sample.label());
    }
}
