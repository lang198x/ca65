# Changelog fragments

Each pull request that releases (`feat`, `fix`, `perf` or `revert`) adds a
file here holding its release note. The release branch writes the next
`CHANGELOG.md` entry from these files and deletes them, so the note is
written with the change and reviewed with the code. The family's
release decision (the 198x family's decision *Decision: how a published crate lands work and describes a release*, private)
says why.

**Name** a fragment `<slug>.<section>.md`. The slug is anything unique, such
as the pull request's number or branch. The section is one of:

| Section | For |
|---|---|
| `summary` | a paragraph opening the entry, for a release that needs one |
| `added` | something new a reader can use |
| `changed` | something that works differently |
| `deprecated` | something going away |
| `removed` | something gone |
| `fixed` | something that was wrong |
| `security` | a vulnerability fixed |
| `performance` | something faster or smaller |

**Write** a section as one or more bullets, and a summary as paragraphs, with
no headings. Say what a reader gets and why it matters, name the specific
thing, and link the pull request:

```markdown
- **A fix, named.** What was wrong, what happens now
  ([#99](https://github.com/lang198x/ca65/pull/99)).
```

A releasing change with nothing to tell a reader takes the `no-changelog`
label instead.
