<!-- metadata
title: "Your first missouri suite"
description: "Create a suite, observe a failure, and verify the repair"
type: tutorial
-->

# Your first missouri suite

You need macOS or Linux and a shell. This exercise uses a new directory so it does not change an existing suite.

## Installation

Install with uv, or choose another route from the [README](../README.md#installation):

```sh
uv tool install msri
```

Check that `missouri` is on PATH:

```console
$ missouri --version
missouri [..]

```

## Create the states

Create and enter a new temporary directory:

```sh
cd "$(mktemp -d)"
```

Initialize the suite. `[CWD]` represents your directory.

```console
$ missouri init
initialized missouri project at [CWD]/.missouri

$ missouri state add clean
created state "clean"

$ missouri state add built
created state "built"

```

`init` made the project configuration in `.missouri/missouri.yml`. Each `state add` made a state directory with its own `.missouri/missouri.yml`.

Keep the project and `built` configurations as `{}`. Write `built/output.txt` with a newline after `hello`:

```text {filename="built/output.txt"}
hello
```

Replace `clean/.missouri/missouri.yml` with:

```yaml {filename="clean/.missouri/missouri.yml"}
transitions:
  - name: create output
    command: "printf 'hello\n' > output.txt"
    target: ../built
```

The transition runs in a copy of `clean`. Its resulting files must match `built`.

## Run the path

```console
$ missouri validate
valid: 2 state(s), 1 transition(s), 1 root(s)

$ missouri list
1. clean → built

1 path(s)

$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step in [..]

```

`[..]` represents your installed version above and elapsed time in test results.

## Check the output

An assertion runs a check at a state, such as reading a file and comparing the complete output. Replace `built/.missouri/missouri.yml` with:

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: output is hello
    command: cat output.txt
    stdout: "hello\n"
```

```console
$ missouri run -v
✓ [1/1]
PASS clean → built [..]
  ✓ clean → built (create output) [..]
    ✓ assert: output is hello [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

`-v` shows the steps and passing assertions within each path.

## Break and repair the expectation

Change `built/output.txt` to `goodbye`, keeping the newline. Run `missouri run` again. It exits 1 and reports:

```text
    differs: output.txt
      expected:
      goodbye

      actual:
      hello
```

The command still writes `hello`; the expected file is wrong. Restore it:

```text {filename="built/output.txt"}
hello
```

Verify the repair with a full run:

```console
$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```
