use doclinks::test_support::{broken, roots, tree};
use doclinks::{BrokenLink, Error, Wrong};

const QUOTED: &str = r#"{"attribution":{"attributableIndex":"1009-1"}}"#;

const IGNORES_QUOTED: &str = r#"
[[ignore]]
file = "sub/quotes.md"
target = '{"attribution":{"attributableIndex":"1009-1"}}'
reason = "quotes an artefact as an example"
"#;

#[test]
fn an_ignored_link_is_not_broken() {
    let root = tree(&[
        ("doclinks.toml", IGNORES_QUOTED),
        ("sub/quotes.md", &format!("as in [this]({QUOTED})\n")),
    ]);

    assert_eq!(broken(&roots(&[root.path()])).unwrap(), vec![]);
}

#[test]
fn an_ignore_spares_only_the_link_it_names() {
    let root = tree(&[
        ("doclinks.toml", IGNORES_QUOTED),
        (
            "sub/quotes.md",
            &format!("as in [this]({QUOTED}) and [gone](gone.md)\n"),
        ),
    ]);

    assert_eq!(
        broken(&roots(&[root.path()])).unwrap(),
        vec![BrokenLink {
            from: root.path().join("sub/quotes.md"),
            target: "gone.md".to_string(),
            wrong: Wrong::NoSuchFile,
        }]
    );
}

#[test]
fn a_config_applies_only_to_its_own_root() {
    let configured = tree(&[("doclinks.toml", IGNORES_QUOTED), ("sub/quotes.md", "")]);
    let other = tree(&[("sub/quotes.md", &format!("as in [this]({QUOTED})\n"))]);

    assert!(matches!(
        broken(&roots(&[other.path(), configured.path()])),
        Err(Error::StaleIgnore { .. })
    ));
}

#[test]
fn an_ignore_for_a_link_that_resolves_is_stale() {
    let root = tree(&[
        (
            "doclinks.toml",
            "[[ignore]]\nfile = \"a.md\"\ntarget = \"b.md\"\nreason = \"was broken\"\n",
        ),
        ("a.md", "see [b](b.md)\n"),
        ("b.md", ""),
    ]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::StaleIgnore { config, file, target })
            if config == root.path().join("doclinks.toml")
                && file == root.path().join("a.md")
                && target == "b.md"
    ));
}

#[test]
fn an_ignore_for_a_link_that_has_gone_is_stale() {
    let root = tree(&[
        ("doclinks.toml", IGNORES_QUOTED),
        ("sub/quotes.md", "no links\n"),
    ]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::StaleIgnore { .. })
    ));
}

#[test]
fn an_ignore_for_a_file_that_has_gone_is_stale() {
    let root = tree(&[("doclinks.toml", IGNORES_QUOTED), ("a.md", "")]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::StaleIgnore { .. })
    ));
}

#[test]
fn an_ignore_without_a_reason_is_refused() {
    let root = tree(&[
        (
            "doclinks.toml",
            "[[ignore]]\nfile = \"a.md\"\ntarget = \"gone.md\"\n",
        ),
        ("a.md", "see [gone](gone.md)\n"),
    ]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::Config { path, .. }) if path == root.path().join("doclinks.toml")
    ));
}

#[test]
fn a_config_with_an_unknown_key_is_refused() {
    let root = tree(&[("doclinks.toml", "skip = [\"a.md\"]\n"), ("a.md", "")]);

    assert!(matches!(
        broken(&roots(&[root.path()])),
        Err(Error::Config { .. })
    ));
}
