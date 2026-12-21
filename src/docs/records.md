Use this to decide where a piece of project information goes and how to title a commit or pull request. Run it whenever you add to a root record, set work aside, or write a commit or pull request title.

## Inputs

- The three root records: `ROADMAP.md`, `BACKLOG.md` and `GLOSSARY.md`.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.

## Steps

1. Put each item in exactly one record:
   - `ROADMAP.md`: direction, the feature builds the owner wants. Add or change an entry only when the owner asks for it.
   - `BACKLOG.md`: work set aside. Keep the heading `## Deferred` on its own line, outside any code fence; `agstd check` fails without it.
   - `GLOSSARY.md`: terms this repo uses in its own way, one `- **term**: meaning` line each.
2. When a build sets work aside, add it to `BACKLOG.md` under `## Deferred` in the same change that set it aside, not in a later one. Write one `- ` item per piece of work. Say what it is, why it was set aside, and which change or branch it came from. Give enough context (paths, the failing case, the open question) for someone to pick it up cold.
3. When a planning or spec session finds something slightly outside its scope, or work another repo needs, add it to `BACKLOG.md` in that session's change, as a `- ` item above `## Deferred`, with its source (the plan or spec path).
4. Do not start parallel records. A root `CONCEPTS.md`, `TERMS.md`, `TODO.md`, `TODOS.md`, `ISSUES.md`, `PLAN.md` or `CHANGELOG.md` draws a `warn:` from `agstd check`. Move its content into the right record and delete it, or cut it down to a redirect: at most five lines, no heading, and a Markdown link to the real record.
5. Title every commit and pull request `<type>[(scope)][!]: <description>`. Pick the type by what the change does for a user of the repo:
   - `feat`: new behaviour. `fix`: corrects wrong behaviour. `perf`: faster or smaller, same behaviour. `revert`: undoes an earlier commit.
   - `docs`: documentation only. `test`: tests only. `refactor`: code restructured, same behaviour. `style`: formatting only. `build`: build system or dependencies. `ci`: CI configuration. `chore`: anything else that changes no behaviour.
   - A change of several kinds takes the first type in that list that fits any part of it: tests and docs that come with a `feat` make it a `feat`. `docs` fits only a change that is all documentation, so a `test`, `refactor`, `build`, `ci` or `chore` change that also updates a README line keeps its own type.
   - The scope is optional: the lowercase name of the subsystem or directory changed, such as `(check)`.
6. Write the description as the outcome a user sees, because the title becomes a changelog line: `feat`, `fix`, `perf` and `revert` are listed under Changes, and the other types are only counted. Write "reject a pin with leading zeros", not "update pin.rs".
7. Mark a breaking change with `!` before the colon, or with a body line starting `BREAKING CHANGE: `. Keep the `!` in the pull request title too, so the mark survives a squash or merge.
8. Test each header before you use it. Write the message to a temporary file outside the repo (`msg=$(mktemp)`) and run `agstd hook commit-msg "$msg"` from inside the repo. Exit 0 with no output means it is valid; exit 1 prints the reason on stderr. The hook sets no length or case limit. Test a pull request title the same way. A title must also be a plain header: it may not start with `Merge `, `Revert "`, `fixup! `, `squash! ` or `amend! `. The hook accepts those forms, so check this part by eye.
9. Batch loose documentation edits, such as typos, stale links and small wording fixes found while doing other work. Note them as you go. When your current change is handed over, make one focused `docs:` change with all of them. Do not slip them into a feature change, and do not open one change per fix.
10. Never edit `docs/changelog/YYYY-MM.md` by hand. When the owner asks for a changelog, run `agstd changelog <YYYY-MM> --write` on an up-to-date checkout of the trunk. Commit the written file alone as `docs: refresh changelog <YYYY-MM>`.

## Done when

- Each new item sits in the one record it belongs to, and every set-aside item is under `## Deferred` in the change that set it aside.
- `agstd check --staged` exits 0, with no `warn:` line for a duplicate record.
- Every commit header and the pull request title pass `agstd hook commit-msg`, the title is a plain header, and any breaking mark is kept.
