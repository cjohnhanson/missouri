<!-- metadata
title: "How to ignore files"
description: "Exclude untested files while checking neighboring output"
type: how-to
-->

# How to ignore files

Ignore a file when neither its contents nor its existence matters to the test. A [custom comparison](how-to-compare-changing-files.md) requires the file to exist and can check the parts that matter.

You need missouri and an existing suite. Work in the project root. The example's `before → after` transition creates `logs/run.log`, `run-id.txt`, and `logs-summary.txt`; the saved `after` state contains only the summary, with `ok` and a newline.

Use gitignore patterns for suite-wide exclusions. Use a comparator for one file on one transition: its `path` is relative to the state, such as `run-id.txt`, and takes no patterns. Do not use a comparator's `path: logs/` for a folder; it also hides `logs-summary.txt`.

In a chain, the ignored file remains for the next step, which needs its own comparator rule unless `.missouri/ignore` excludes the file throughout the suite.

## Exclude the folder and file

Add `logs/` to the ignore file, keeping any existing patterns. Without `test_dir`, the file is `.missouri/ignore`:

```gitignore {filename=".missouri/ignore"}
logs/
```

With `test_dir`, use `<test_dir>/.missouri/ignore` instead. missouri does not read the project root's ignore file in that layout.

Patterns start at each state's folder: `/logs/` matches there, but `after/logs/` does not. If the saved state lacks `logs`, ignoring `logs/run.log` still leaves `extra: logs`; `logs/` excludes both. To keep checking other files inside `logs`, save those expected files and ignore just `logs/run.log`.

Keep `ignore: true` in the item; a [path alone](config-format.md#files) can execute the result file instead of ignoring it.

On your existing transition, add the `run-id.txt` item to `comparators.files`, creating either key if absent. Keep its command, target, other fields, and other list items. The complete example becomes:

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: write logs
    command: "mkdir -p logs && printf 'trace\n' > logs/run.log && printf '42\n' > run-id.txt && printf 'ok\n' > logs-summary.txt"
    target: ../after
    comparators:
      files:
        - path: run-id.txt
          ignore: true
```

## Check the summary

```console
$ missouri run
✓ [1/1]
PASS before → after [..]

1 passed, 0 failed, 1 step in [..]

```

Change `after/logs-summary.txt` to `wrong` and rerun. The path fails with `differs: logs-summary.txt`, showing that the folder rule leaves the neighboring file covered. Restore `ok` and its newline, then run again.
