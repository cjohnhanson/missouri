<!-- metadata
title: "How to check exact command output"
description: "Require stdout or stderr without losing the command exit status"
type: how-to
-->

# How to check exact command output

You need missouri on PATH and a suite. Work in the project root, with states under `test_dir` if configured. The example has a path `clean → built`; `built/output.txt` contains `hello` and a newline, and an assertion checks that the file exists.

For output from a transition, put `stdout` or `stderr` beside its `command`. To query a resulting state, add an assertion there as below. Check that your state appears on a path in `missouri list`; a state on no path is skipped.

For a command that must fail, use an [error assertion](how-to-check-errors.md).

## Add the output check

Add the new item to the state's existing `assertions` list. If the key is absent, create it. If the file contains `{}`, replace it with the new list. The complete example file keeps its earlier assertion:

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: output exists
    command: test -f output.txt
  - name: greeting
    command: cat output.txt
    stdout: "hello\n"
    stderr: ""
```

The text must match the whole stream, including newlines. YAML double quotes turn `\n` into a newline; single quotes do not. An omitted field leaves that stream unchecked. The command must also exit 0.

Keep assertions read-only: their files can affect the next transition. To check for absent text, use `command: 'grep -q secret output.txt; test $? -eq 1'`. It rejects a match and a read error, whereas `! grep` can pass on a missing file.

## Run the check

```console
$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step, 2 assertions in [..]

```

Change the assertion's expected text to `goodbye\n` and rerun. It fails on the output mismatch. Restore `hello\n` and run the suite again.
