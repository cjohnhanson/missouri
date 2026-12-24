<!-- metadata
title: "How to add cases to a suite"
description: "Add a command sequence or an alternative outcome"
type: how-to
-->

# How to add cases to a suite

Start with a passing suite and missouri on PATH. Work in the project root; if `test_dir` is set, put state files under that directory. The example starts with `clean → built`, where `built/output.txt` contains `hello` and a newline and an assertion checks that the file exists.

Transitions must exit 0. For a command that must fail, use an [error assertion](how-to-check-errors.md); for exact stdout or stderr, see [output checks](how-to-check-output.md).

Use your own state names and commands in place of these. Each new state needs all the files expected after its command, including files the command leaves unchanged.

## Extend the path

Create a new expected state, here `extended`. A target already visited on this path will not run:

```yaml {filename="extended/.missouri/missouri.yml"}
{}
```

```text {filename="extended/output.txt"}
hello
again
```

In `built/.missouri/missouri.yml`, add the transition to the existing `transitions` list. If the key is absent, create it; replace `{}` if present. Keep other fields and list items. The example's complete file becomes:

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: output exists
    command: test -f output.txt
transitions:
  - name: add greeting
    command: "printf 'again\n' >> output.txt"
    target: ../extended
```

Targets are relative to the source state. Leave `entrypoint: true` off `built`: it would split the chain and start the second command from saved files.

```console
$ missouri list
1. clean → built → extended

1 path(s)

$ missouri run
✓ [1/1]
PASS clean → built → extended [..]

1 passed, 0 failed, 2 steps, 1 assertion in [..]

Slowest transitions:
  [..]
  [..]

```

## Add an alternative

Add another item to `clean`'s `transitions` list. Here it reaches the same expected state with a different command; the first item stays:

```yaml {filename="clean/.missouri/missouri.yml"}
transitions:
  - name: create output
    command: "printf 'hello\n' > output.txt"
    target: ../built
  - name: create both greetings
    command: "printf 'hello\nagain\n' > output.txt"
    target: ../extended
```

Run `missouri list` and check for both `clean → built → extended` and `clean → extended`, then run `missouri run`. The example passes two paths. Path numbers and timing order can vary.

Change `again` to `wrong` in `extended/output.txt` and run again. Both paths fail with `differs: output.txt`. Restore `again` and run the suite once more to check the repair.
