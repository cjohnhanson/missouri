<!-- metadata
title: "How to run a suite in CI"
description: "Make failed or empty suites stop a GitHub Actions job"
type: how-to
-->

# How to run a suite in CI

You need a committed suite, its dependencies, and permission to configure required checks in GitHub. The example's project root is `tests/missouri`.

Use an existing workflow if it runs on every pull request, or create `.github/workflows/missouri.yml`. A required check that does not run blocks the pull request.

For workspace `members`, run the script below once per member. A combined listing can contain zero and positive path counts; a member without states stops discovery before later members run.

## Reject an empty suite

Save `ci/test-missouri.sh` at the repository root. Its argument is the project root, where the project configuration lives, even when `test_dir` puts states elsewhere:

```sh {filename="ci/test-missouri.sh"}
#!/bin/sh
set -eu
cd "$1"
missouri_bin=$(command -v missouri) || :
: "${missouri_bin:?not found on PATH}"
paths=$("$missouri_bin" list) || exit 1
printf '%s\n' "$paths"
printf '%s\n' "$paths" | grep -Eq '^[1-9][0-9]* path\(s\)$' || {
    printf 'no test path\n' >&2
    exit 1
}
exec "$missouri_bin" run
```

Run it locally:

```console
$ sh ci/test-missouri.sh tests/missouri
1. clean → built

1 path(s)
...

1 passed, 0 failed, 1 step in [..]

```

Replace the example's expected file:

```text {filename="tests/missouri/built/output.txt"}
goodbye
```

```console
$ sh ci/test-missouri.sh tests/missouri
? 1
1. clean → built

1 path(s)
...
    differs: output.txt
      expected:
      goodbye
      
      actual:
      hello

0 passed, 1 failed, 1 step in [..]

```

Restore it:

```text {filename="tests/missouri/built/output.txt"}
hello
```

Remove the example's transition to check a suite without a path:

```yaml {filename="tests/missouri/clean/.missouri/missouri.yml"}
{}
```

```console
$ sh ci/test-missouri.sh tests/missouri
? 1

0 path(s)
no test path

```

Restore the transition:

```yaml {filename="tests/missouri/clean/.missouri/missouri.yml"}
transitions:
  - name: create output
    command: "printf 'hello\n' > output.txt"
    target: ../built
```

```console
$ sh ci/test-missouri.sh tests/missouri
1. clean → built

1 path(s)
...

1 passed, 0 failed, 1 step in [..]

```

## Add the job

The action builds missouri from source, including at a release tag, and caches the result. The runner needs Rust 1.88 or newer and a C compiler. The action installs neither test dependencies nor your program, and does not run the suite.

Add this job to your workflow, keeping its other jobs, or save the complete example as `.github/workflows/missouri.yml`:

```yaml
name: missouri
on: [push, pull_request]
permissions:
  contents: read
jobs:
  suite:
    name: missouri-suite
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: cjohnhanson/missouri@v0.2.5
        with:
          ref: v0.2.5
      - run: sh ci/test-missouri.sh tests/missouri
```

Install your test dependencies before the script step. If you use `packages`, install Nix on the runner, or install the programs in the job and set `MISSOURI_SANDBOX=preinstalled`. The suite's `setup` can build its [local executable](how-to-test-a-local-build.md). For members, add a script step for each project root.

## Require the check

Commit the script and workflow together. Push and confirm that `missouri-suite` passes, then require it in branch protection or a ruleset. If the workflow runs only on pull requests, open the first pull request to make the check appear. On a test pull request, change an expected file and confirm that the failed job blocks merging. Restore the file and confirm a passing check.
