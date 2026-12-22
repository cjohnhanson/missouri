---
title: state add accepts names that escape the project directory
status: todo
priority: '3'
assignee: null
due_date: null
labels:
- bug
depends_on: []
created: 2026-12-22T19:51:40Z
updated: 2026-12-22T19:51:40Z
---

`missouri state add` accepts `../x` as a state name and creates the state beside the project directory. A state should be a directory inside the project, with its own config directory and `missouri.yml`. The command also accepts a `--from` value that points outside the project.

This minor defect waits because the current fixes cover only defects that destroy text.

## Cause

`add_state` (src/scaffold.rs:24) joins the name to the project root with `root.join(name)` without checking it, then creates `<root>/<name>/<config dir>/missouri.yml`. With `../x`, that path leaves the project. The `--from` value follows the same pattern: `root.join(source_name)` supplies the source path to `copy_dir_all`.

`StateAddArgs` in src/cli.rs describes `name` as "Name of the new state (becomes the directory name)" but does not enforce a plain directory name.

## Reproduction (missouri 0.2.6; main at 8db881e)

In a missouri project, run `missouri state add` with `../x` as the state name. The command creates `x` beside the project root, including its config directory and `missouri.yml`, instead of refusing the name.

To exercise the source path, add a state with a plain directory name and set `--from` to `../x`, pointing to the state outside the project. The command uses that outside directory as the copy source instead of refusing the value.

## Acceptance

- `state add` refuses both a state name and a `--from` value unless each is a single plain directory name: no `/`, `\`, `..`, or leading `.`. The error states this rule.
- Tests first reproduce the gap with `../x` in each argument, then verify that the command rejects it before creating or copying a state.
