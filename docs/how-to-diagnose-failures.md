<!-- metadata
title: "How to diagnose a failing test"
description: "Identify the failing comparison, reproduce a transition, and verify a repair without accepting incorrect fixtures."
type: how-to
-->

# How to diagnose a failing test

Start at the suite's root, the directory containing its states. Use `-d /path/to/suite` with the commands below if the shell is elsewhere. The [getting-started tutorial](getting-started.md) supplies a small suite with an intentional failure. The examples below run in a suite like that one, at its failing step.

## Check discovery before execution

```console
$ missouri validate
valid: 2 state(s), 1 transition(s), 1 root(s)

$ missouri list --show paths
1. clean → built

1 path(s)

$ missouri list --show transitions
clean → built (create output)

```

Validation checks the graph without executing transitions. If it reports an invalid target or configuration, correct that first. Confirm that the expected transition belongs to a listed path. A test cannot verify a command that the graph never executes.

Run the suite with details:

```console
$ missouri run -v
? 1
✗ [1/1]
FAIL clean → built [..]
  ✗ clean → built (create output) [..]
    differs: output.txt
      expected:
      goodbye
      
      actual:
      hello

0 passed, 1 failed, 1 step, 1 assertion in [..]

```

Find the first failing step in a path. Later steps on that path do not run after failure. Separate command failure from a filesystem mismatch or an assertion failure before changing the fixture.

| Failure | Inspect | Repair |
| --- | --- | --- |
| Command exits with a non-zero status | Command, its exit code, and its stderr | After checking the intended behavior, repair the command or the source fixture it needs. |
| Stdout or stderr differs | Exact expected and actual text, including newlines | Correct output handling or the assertion. Do not remove a meaningful check to hide the difference. |
| File differs or is missing | Target fixture and command result | Decide whether the implementation is wrong or the expected behavior changed. Update only the incorrect side. |
| Extra file appears | The file's purpose and whether it is stable | Include required output in the fixture. Ignore only output that the test deliberately does not verify. |
| Assertion fails | The assertion command and state where it runs | Reproduce the property check independently before changing it. |

## Separate assertions from transitions

```console
$ missouri run --check-only -v
? 1
✗ [1/1]
FAIL clean → built [..]
  ✗ built → built (create output) [..]
    ✗ assert: output contains hello [..]
      command exited with 1

0 passed, 1 failed, 1 step, 1 assertion in [..]

$ missouri run --no-check -v
? 1
✗ [1/1]
FAIL clean → built [..]
  ✗ clean → built (create output) [..]
    differs: output.txt
      expected:
      goodbye
      
      actual:
      hello

0 passed, 1 failed, 1 step in [..]

```

`--check-only` checks assertions against copies of the fixture states. It does not rerun the transition or inspect a previous failed run's directory. `--no-check` runs transitions and filesystem comparisons but skips assertions. These diagnostic runs cover different properties; rerun the complete suite after repair.

## Inspect a command's resulting files

Use `--keep-temp` to keep each temporary test directory after the run.

```console
$ missouri run --keep-temp -v
? 1
missouri: kept temporary directory: [PARENT]/tmp/[..]
✗ [1/1]
FAIL clean → built [..]
  ✗ clean → built (create output) [..]
    differs: output.txt
      expected:
      goodbye
      
      actual:
      hello

0 passed, 1 failed, 1 step, 1 assertion in [..]

```

For each directory, read the path in `missouri: kept temporary directory: <path>` on stderr. Inspect the files in that directory for the actual test result. Remove the directory when the investigation ends.

## Verify the change

Review the implementation and fixture diff together. If an expected result changed, state why the new result is correct.

In this suite, the transition is correct and the fixture is wrong. Write `hello` back into `built/output.txt`:

```text {filename="built/output.txt"}
hello
```

Then run:

```console
$ missouri validate
valid: 2 state(s), 1 transition(s), 1 root(s)

$ missouri run -v
✓ [1/1]
PASS clean → built [..]
  ✓ clean → built (create output) [..]
    ✓ assert: output contains hello [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

Both commands must succeed. A passing `--no-check` run alone leaves assertions untested. A full run of a suite with agent assertions runs Claude Code evaluations. These evaluations need Claude Code with configured access and can incur model charges. See [agent assertions](writing-tests.md#agent-assertions).
