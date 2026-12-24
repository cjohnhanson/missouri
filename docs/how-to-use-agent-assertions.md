<!-- metadata
title: "How to use agent assertions"
description: "Configure a judgment check and remove stale verdicts before a run"
type: how-to
-->

# How to use agent assertions

An agent assertion judges the saved state, never the command's new output. It can help assess instructions whose files a full run compares byte for byte. For ignored files or files accepted by a comparator, it judges the saved version instead. Use [command assertions](how-to-check-output.md) for deterministic requirements.

You need missouri and a signed-in `claude` on PATH. Each evaluation can cost money. Work in the project root. The example has `clean → built`, with `instructions.txt` in `built` and an assertion checking that it exists.

Choose a last state reached by one path, because concurrent paths share its verdict. The agent leaves `.missouri-verdict` in that state's folder. A leftover file can fail the next comparison or supply an old passing verdict when the agent writes none. Delete it before each run; do not ignore it in missouri. Added write tools can change saved files.

## Make the sign-in available

missouri clears the environment. On macOS, `USER` makes the agent's existing sign-in available; `HOME` alone does not. Save this wrapper as `.missouri/bin/claude`; it sets `USER` on any machine and removes its own directory from PATH before finding the installed program:

```sh {filename=".missouri/bin/claude"}
#!/bin/sh
USER=$(id -un) PATH=${PATH#*:} exec claude "$@"
```

```console
$ chmod +x .missouri/bin/claude

```

For `test_dir`, use its `.missouri/bin/`. A key from CI's secret store does not reach the agent: missouri passes it no CI variables.

## Add the judgment

Save `built/.missouri/readability.md`:

```markdown {filename="built/.missouri/readability.md"}
---
max_cost_cents: 50
---

Read instructions.txt. Check that it names the required input,
the command to run, and how to recognize success.
Return a failing verdict with the missing detail if any is absent.
```

Add the item to the state's existing `assertions` list, or create the key if absent, replacing `{}`. The complete example is:

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: instructions exist
    command: test -f instructions.txt
  - name: instructions are usable
    agent: readability
```

The budget becomes `--max-budget-usd 0.50`. Default tools are `Read`, `Glob`, `Grep`, and `Bash(missouri agent*)`; the agent finishes with `missouri agent pass` or `missouri agent fail <details>`.

## Run and inspect the verdict

Add `.missouri-verdict` to Git's ignore file. From the project root, run `rm -f built/.missouri-verdict && missouri run -v`.

With `test_dir`, use `<test_dir>/built/.missouri-verdict`. A pass prints `✓ assert: instructions are usable`; no verdict fails the assertion.

Remove the command from the saved instructions, clean the verdict, and run `missouri run --check-only -v`. Check for a failing judgment. Restore the instructions, clean the verdict, and run the full suite again.
