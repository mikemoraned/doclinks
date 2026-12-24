use std::fs;
use std::path::{Path, PathBuf};

use doclinks::{BrokenLink, Docs, Error, Wrong};
use tempfile::TempDir;

fn tree(files: &[(&str, &str)]) -> TempDir {
    let root = tempfile::tempdir().unwrap();
    for (path, markdown) in files {
        let file = root.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, markdown).unwrap();
    }
    root
}

fn roots(dirs: &[&Path]) -> Vec<PathBuf> {
    dirs.iter().map(|dir| dir.to_path_buf()).collect()
}

fn broken(roots: &[PathBuf]) -> Result<Vec<BrokenLink>, Error> {
    let docs = Docs::under(roots)?;
    let per_file = docs
        .files()
        .iter()
        .map(|file| docs.broken_links_in(file))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(per_file.concat())
}

#[test]
fn the_files_are_every_markdown_file_under_the_roots_in_order() {
    let root = tree(&[("b.md", ""), ("a.md", ""), ("sub/c.md", ""), ("d.txt", "")]);

    assert_eq!(
        Docs::under(&roots(&[root.path()])).unwrap().files(),
        [
            root.path().join("a.md"),
            root.path().join("b.md"),
            root.path().join("sub/c.md"),
        ]
    );
}

#[test]
fn a_file_reports_only_its_own_broken_links() {
    let root = tree(&[
        ("a.md", "see [gone](gone.md)\n"),
        ("b.md", "see [lost](lost.md)\n"),
    ]);
    let docs = Docs::under(&roots(&[root.path()])).unwrap();

    assert_eq!(
        docs.broken_links_in(&root.path().join("b.md")).unwrap(),
        vec![BrokenLink {
            from: root.path().join("b.md"),
            target: "lost.md".to_string(),
            wrong: Wrong::NoSuchFile,
        }]
    );
}

#[test]
fn links_to_a_file_and_its_heading_resolve() {
    let root = tree(&[
        (
            "a.md",
            "see [b](sub/b.md#the-heading) and [here](#a)\n\n# A\n",
        ),
        ("sub/b.md", "# The heading\n\nback to [a](../a.md)\n"),
    ]);

    assert_eq!(broken(&roots(&[root.path()])).unwrap(), vec![]);
}

#[test]
fn a_link_to_a_missing_file_is_broken() {
    let root = tree(&[("a.md", "see [gone](gone.md)\n")]);

    assert_eq!(
        broken(&roots(&[root.path()])).unwrap(),
        vec![BrokenLink {
            from: root.path().join("a.md"),
            target: "gone.md".to_string(),
            wrong: Wrong::NoSuchFile,
        }]
    );
}

#[test]
fn a_link_to_a_missing_heading_is_broken() {
    let root = tree(&[("a.md", "see [b](b.md#elsewhere)\n"), ("b.md", "# Here\n")]);

    assert_eq!(
        broken(&roots(&[root.path()])).unwrap(),
        vec![BrokenLink {
            from: root.path().join("a.md"),
            target: "b.md#elsewhere".to_string(),
            wrong: Wrong::NoSuchHeading,
        }]
    );
}

#[test]
fn a_broken_link_names_its_file_target_and_fault() {
    let link = BrokenLink {
        from: PathBuf::from("docs/a.md"),
        target: "b.md#elsewhere".to_string(),
        wrong: Wrong::NoSuchHeading,
    };

    assert_eq!(
        link.to_string(),
        "docs/a.md: b.md#elsewhere — no such heading"
    );
}

#[test]
fn every_root_is_checked() {
    let first = tree(&[("a.md", "fine\n")]);
    let second = tree(&[("b.md", "see [gone](gone.md)\n")]);

    assert_eq!(
        broken(&roots(&[first.path(), second.path()])).unwrap(),
        vec![BrokenLink {
            from: second.path().join("b.md"),
            target: "gone.md".to_string(),
            wrong: Wrong::NoSuchFile,
        }]
    );
}

#[test]
fn a_dotted_directory_is_skipped_under_a_root_but_checked_as_one() {
    let root = tree(&[
        ("a.md", "fine\n"),
        (".hidden/b.md", "see [gone](gone.md)\n"),
    ]);
    let hidden = root.path().join(".hidden");

    assert_eq!(broken(&roots(&[root.path()])).unwrap(), vec![]);
    assert_eq!(
        broken(&roots(&[&hidden])).unwrap(),
        vec![BrokenLink {
            from: hidden.join("b.md"),
            target: "gone.md".to_string(),
            wrong: Wrong::NoSuchFile,
        }]
    );
}

#[test]
fn a_generated_directory_is_skipped() {
    let root = tree(&[
        ("a.md", "fine\n"),
        ("target/b.md", "see [gone](gone.md)\n"),
        ("node_modules/c.md", "see [gone](gone.md)\n"),
    ]);

    assert_eq!(broken(&roots(&[root.path()])).unwrap(), vec![]);
}

#[test]
fn a_root_without_markdown_is_refused() {
    let root = tree(&[("notes.txt", "see [gone](gone.md)\n")]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::NoDocs(dir)) if dir == root.path()
    ));
}

#[test]
fn a_missing_root_is_refused() {
    let root = tree(&[]);
    let missing = root.path().join("missing");

    assert!(matches!(
        broken(&roots(&[&missing])),
        Err(Error::Walk { root, .. }) if root == missing
    ));
}
