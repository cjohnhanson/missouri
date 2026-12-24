<!-- metadata
title: "How to diagnose a failing test"
description: "Find a failure, inspect its result, and verify a repair"
type: how-to
-->

# How to diagnose a failing test

You need missouri and the failing suite. Work in the project root, or add `-d /absolute/project`. If configured, `test_dir` locates the states.

The example's `clean → built` transition writes `hello`; the saved `built/output.txt` wrongly contains `goodbye`, and its assertion expects `hello`. If the suite has agent assertions, delete their states' `.missouri-verdict` files before each run below, including `--no-check`. Delete them again after the final run. Leftover files can cause comparison failures or stale verdicts.

## Find the failing step

```console
$ missouri validate
valid: 2 state(s), 1 transition(s), 1 root(s)

$ missouri list
1. clean → built

1 path(s)

```

Fix configuration errors first. `list` shows states on paths, not commands. Find the transition in `<state>/.missouri/missouri.yml` and check the project file, `missouri.yml` or `.missouri/missouri.yml`; see [configuration locations](config-format.md#locations-and-precedence). Then run `missouri run -v`.

Commands lack HOME and other undeclared variables, and PATH starts with `.missouri/bin`. A command that works in your shell can therefore fail here.

| Report | Inspect |
| --- | --- |
| Command failure | Program, arguments, exit status, stderr |
| Output mismatch | Expected text, actual text, newlines |
| Missing, extra, or differing file | Result and expected state |
| Environment difference | Project and state `env`, including source-only variables |
| Assertion failure | Check command and the state it checks |

`-v` includes passing steps and assertions. Failed commands show up to ten stderr lines. If the first state has an assertion, the first transition's failure hides its exit code and stderr, even with `-v`; later transition failures show both. File diffs stop at ten lines; files over 1000 bytes get a size message.

## Separate the checks

`missouri run --check-only` tests saved states. `missouri run --no-check` runs transitions and comparisons without assertions. Both run setup; neither updates expected files. Here both fail on the incorrect saved file.

## Keep the result

Create a directory outside the suite, then use its absolute path in place of `/absolute/folder`. Temporarily replace the failing transition's command with this block, inserting the original command where shown. It requires a host shell: neither `shell: false` nor `docker: true` works here.

```yaml
command: |
  out=$(mktemp -d /absolute/folder/result.XXXXXX) || exit 1
  (
  ORIGINAL COMMAND
  ) 2>"$out.err"; status=$?
  echo "exit $status" >"$out.status"
  cp -R . "$out"
  exit "$status"
```

Rerun. Each execution creates a new result folder. Read its files and the adjacent `.err` and `.status` files, which also reveal a hidden command failure.

For a failed command assertion, wrap its command with the same block and repeat the failing run, keeping `--check-only` if used. This preserves its environment, helpers, and services.

## Repair the cause

Restore each command you changed. If the program is wrong, repair and rebuild it. If the expectation is wrong, correct the saved files, keeping the state's `.missouri/` folder when copying from a result.

Here, restore `built/output.txt`:

```text {filename="built/output.txt"}
hello
```

```console
$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

Remove the captured files after inspection.
