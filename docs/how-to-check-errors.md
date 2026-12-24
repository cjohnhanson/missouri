<!-- metadata
title: "How to test an expected error"
description: "Require a failing command and its intended error message"
type: how-to
-->

# How to test an expected error

You need missouri and your program on the test PATH, plus a state reached by a path in `missouri list` with no transitions leaving it. Use an assertion for an expected failure; transitions require success. On an earlier state, files written by the assertion affect the next transition. An assertion on a path's starting state also suppresses the exit code and stderr if its first transition fails.

Work in the project root, with states under `test_dir` if set. The example has `clean → built`, an assertion that checks `output.txt` exists, and a `my-tool` helper that prints `error: unknown option` with a newline to stderr and exits 2.

Check the exit code and a non-empty error message together. This rejects a missing program as well as a different error.

## Add the error check

Add an item to that state's `assertions` list, using your program's invocation, exit code, and complete stderr, including newlines. Use `stdout: ""` for silent stdout; otherwise supply its complete text or omit the field to leave it unchecked. If the key is absent, create it; replace `{}` if present. The complete example keeps its earlier assertion:

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: output exists
    command: test -f output.txt
  - name: reject unknown option
    command: 'my-tool --unknown; test $? -eq 2'
    stderr: "error: unknown option\n"
    stdout: ""
```

The shell checks the program's exit code, and missouri checks its captured output in the same assertion.

## Test the expectation

```console
$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step, 2 assertions in [..]

```

Change the expected error message and rerun. The assertion fails because the actual message differs. Restore the expected message and run the suite again.
