# Research records

[HLJOMR](../../README.md) · [日本語](README.ja.md) · [Instrument catalog](../../instruments/)

How can you check what a model did at a particular point in its development? Each study links the design, the source code and the measurements for that version. A list of file fingerprints lets you check the contents later.

| Study | What it contains | Public record |
| --- | --- | --- |
| I-057 | [English listening guides and publication history](I-057/) | [Manifest](I-057.sha256) |
| I-056 | [294 additional tests](I-056/extra.csv) and [392 reference renders](I-056/results.csv) after changes to brass instruments and double bass | [PR 61](https://github.com/kajisho5/hljomr/pull/61) · [Manifest](I-056.sha256) |
| I-055 | [The first 98 single-note models](I-055/) and [their measured output](I-055/results.csv) | [PR 60](https://github.com/kajisho5/hljomr/pull/60) · [Manifest](I-055.sha256) |
| I-054 | [The original 100 designs](https://github.com/kajisho5/hljomr/tree/289e52f007f841877f0f54e523280d06406445a1/instruments) and nine ensemble plans | [PR 59](https://github.com/kajisho5/hljomr/pull/59) · [Manifest](I-054.sha256) |

## Verify a snapshot

Use a full clone with the history of `origin/main`. Run these commands from the repository root in a shell with Git, tar and sha256sum. Change the study number to check another version. The files are unpacked into a temporary directory so your work stays untouched.

```sh
study=I-056
rev=$(git log -1 --diff-filter=A --format=%H origin/main -- "docs/disclosure/$study.sha256")
test -n "$rev" || exit 1
dir=$(mktemp -d)
git archive "$rev" | tar -x -C "$dir"
(cd "$dir" && sha256sum -c "docs/disclosure/$study.sha256")
```

## Publish another study

1. Check permissions to publish, including third-party material, confidentiality and potential patent filings. Keep recordings, built binaries and credentials out of the public tree.
2. Pick a new study number. In `docs/disclosure/I-NNN/README.md`, describe what changed, how to reproduce it, what failed and what remains untested. Include measurements for changes that affect sound.
3. Stage the report, research files and results. Replace NNN below with the new number. The script reads the Git index, so it omits unstaged work.

```sh
git diff --cached --stat
python3 tools/disclosure.py seal I-NNN
git add docs/disclosure/I-NNN.sha256
python3 tools/disclosure.py check --base origin/main
```

4. Open a public pull request. The [checks](../../.github/workflows/research.yml) compare the manifest with the staged research tree and reject edits to earlier records. Correct an earlier result by publishing a new study.
5. Record the source commit, public pull request, publication dates and repository visibility. Retain the exact version with its manifest.

## What publication can establish

A public description of a method may be relevant as prior art. A hash verifies file contents. To establish when material became public, also check the hosting record and any independent archives. The project does not provide certified timestamps or a patent opinion. Public disclosure can affect the authors’ own patent options, and later improvements may still qualify for protection.

[Japanese legal references and detailed procedures](README.ja.md) · [Research history](../HANDOFF.md)
