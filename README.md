# doclinks

doclinks checks that the relative links between markdown files resolve. Every target file must
exist, and every `#heading` must name a heading the target has. This README covers what it checks
and how to install and run it.

## Installing it

Install it once per machine:

    cargo install --git https://github.com/mikemoraned/doclinks

The binary lands in `~/.cargo/bin`. A project runs it over each directory of docs:

    doclinks <ROOT>...

doclinks checks every `.md` file under each root, and reports each file as a test of its own. A
file fails when any of its links is broken, and its failure lists each broken link. doclinks exits
non-zero if any file fails. It also exits non-zero, before any test, if a root holds no markdown
file or cannot be read.

Arguments after `--` go to the test harness, which takes the options of Rust's built-in one. A
filter picks the files whose paths contain it, and `--list` names the files without checking them:

    doclinks docs -- medallion
    doclinks docs -- --list

## What it checks

A walk under a root skips any directory whose name starts with `.`, and the generated trees
`target` and `node_modules`. A root itself is never skipped, so passing a dotted directory as a
root checks it.

[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) reads each file, so a link
inside a code span or a fenced block is not a link, and a `#` inside one is not a heading. A URL
is left alone, and so is a path starting with `/`, since it names a route from a site's root
rather than a file. A `#heading` with no path is checked against the file it is written in.

A heading is compared in the form GitHub gives its anchor: lowercased, with spaces turned to
hyphens, and with punctuation other than `_` and `-` dropped. A link to a heading must use that
form.

## Ignoring a link

A root can hold a `doclinks.toml` that names links to ignore. Each entry gives the file, relative
to the root, the link's target exactly as written, and the reason for ignoring it:

```toml
[[ignore]]
file = "notes/quotes.md"
target = "example.md"
reason = "quotes a link as an example"
```

The config applies only to the root it sits in. doclinks reads it before any test, and fails if
the config holds an unknown key or an entry without a reason. It also fails if an entry names a
link that is gone or now resolves, so the config cannot outlive the links it covers.

## Working on it

    just prerequisites   # cargo-audit, cargo-nextest, cargo-edit, and jq
    just build           # the release binary
    just test            # the tests
    just outdated        # each pinned crate with a newer release
    just audit           # each crate in Cargo.lock against the RustSec advisory database

If `just audit` flags a crate, run `just audit-update`, and commit the changed `Cargo.lock` on its
own. That recipe moves each flagged crate to its newest compatible release, then audits again. A
crate the second audit still flags needs a major version or a dependent's upgrade.

The resolver skips a release less than seven days old, through `global-min-publish-age` in
`.cargo/config.toml`. `just audit-update` lifts that age for its own update, so a security fix
lands the day it is published.
