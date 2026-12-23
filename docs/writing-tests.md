<!-- metadata
title: "How to write missouri tests as state graphs"
description: "How to model tests as state graphs with transitions, assertions, and services"
type: guide
-->

# How to write missouri tests as state graphs

A state is a directory. A transition is a shell command. Missouri copies
a state to a temp directory, runs the transition command, and diffs the
result against the target state directory.

Say your CLI starts with the files in state A. You run `my-tool init`,
and the result must match the files in state B. So state A holds a
transition with the command `my-tool init` and the target state B.

A state can also carry assertions. An assertion is a command that
verifies a property that the filesystem snapshot does not hold, such as
an exit code or the exact stdout.

To add a suite to an existing project, start with
[testing a local build](how-to-test-a-local-build.md). It connects the
project's build output to the commands in the suite.

## Directory structure

```text
my-project/tests/missouri/
├── .missouri/
│   ├── missouri.yml      # project-level config
│   ├── ignore            # gitignore-syntax patterns to exclude from comparison
│   └── bin/              # scripts on PATH during test runs
├── state-a/
│   ├── .missouri/
│   │   └── missouri.yml  # state config (transitions, assertions)
│   ├── file.txt          # fixture files for this state
│   └── src/
│       └── main.rs
├── state-b/
│   ├── .missouri/
│   │   └── missouri.yml
│   └── ...
```

Each state directory holds two things:

1. A `.missouri/missouri.yml` config file. It declares the transitions,
   the assertions, and the environment variables.
2. The files that make up this state. These files are the fixture.

Missouri finds the states by walking the tree and looking for
`<config_dir>/missouri.yml` files. The config directory is `.missouri` by
default, and `--config-dir` changes it. The project root's config is the
project-level config, not a state.

## Project-level config

The project-level `missouri.yml` lives in one of two places. It sits at
the test suite root (`tests/missouri/.missouri/missouri.yml`) or as a
root-level file (`tests/missouri/missouri.yml`). The root-level file wins
when both files exist.

```yaml
# Project-level environment variables. Every state inherits these.
env:
  NO_COLOR: "1"

# Setup commands. They run once, before any test path.
setup:
  - name: "build project"
    command: "cargo build --quiet --manifest-path ../../Cargo.toml"

# Nix packages to provide during a test run
packages:
  - git
  - jq

# Optional: start state discovery in this subdirectory
test_dir: tests/smoke

# Optional: workspace mode. Run several member suites in turn.
members:
  - my-tool/tests/missouri
  - other-tool/tests/missouri
```

> Missouri clears the environment before every command. A command runs with `PATH` and the variables you declare in an `env` block, and with nothing else from the host. When a command fails for no clear reason, check whether it needs a variable that you did not declare.

### Field reference (ProjectConfig)

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `env` | map | `{}` | Environment variables that every state inherits |
| `setup` | list | `[]` | Commands to run before any test path |
| `packages` | list | `[]` | Nix packages to provide through `nix shell` |
| `test_dir` | string | none | The directory where state discovery starts, relative to the config |
| `members` | list | `[]` | Workspace member directories |
| `docker` | bool | `false` | Run every transition inside a Docker container with no network access. It overrides `packages`. An assertion, a comparator, and a service run on the host, so each is refused under `docker: true` |
| `docker_image` | string | `debian:bookworm-slim` | The image the containers run. Requires `docker: true` |

### Setup commands

Setup commands run in order, before any test path. They run on the host,
never inside a sandbox, and they run from the project root directory. The
common use is to build the binary under test.

```yaml
setup:
  - name: "build my-tool"
    command: "cargo build --quiet --manifest-path ../../Cargo.toml"
  - command: "db-seed"
    shell: false
```

Each setup command needs a `command`. The `name` and `shell` fields are
optional. `shell` defaults to `true`, so the command runs through `sh -c`.
Set `shell: false` to run the command directly.

### The ignore file

Put an `ignore` file at `.missouri/ignore`. It uses gitignore syntax.
Missouri removes every path that matches a pattern here from the
filesystem comparison, for every transition.

```gitignore
# .missouri/ignore
.git/
```

A suite that runs git commands ignores `.git/`, because git internals are
not deterministic. The comparison engine uses the `ignore` crate, so the
full gitignore syntax works. That covers `*`, `**`, `!` for negation, `#`
for a comment, and a trailing `/` for a directory.

### The bin directory

Missouri prepends `.missouri/bin/` to PATH during a test run. Put your
custom comparators, test helpers, and wrapper scripts there.

```text
.missouri/bin/
├── validate-settings    # custom comparator
├── compare-issue        # another custom comparator
└── setup-divergent-branch  # test helper
```

## Writing states

### Fixture files

A state directory holds the files that you expect at that point in the
test. Missouri runs a transition in three steps. It copies the source
state to a temp directory. It runs the command there. It then diffs the
temp directory against the target state directory.

Files in `.missouri/` are never part of the fixture. They are config.

### Dotfile fixtures via dot- directories

Git cannot track a `.git/` directory inside a test fixture. Missouri
works around this with the `dot-` convention. At runtime, it restores a
directory named `.missouri/dot-<name>/` as `.<name>/` in the temp
directory.

```text
initialized/.missouri/
├── missouri.yml
├── dot-git/         # becomes .git/ at runtime
│   ├── HEAD
│   └── config
└── dot-my-tool/     # becomes .my-tool/ at runtime
    └── .gitkeep     # .gitkeep files are skipped during restoration
```

Missouri skips every `.gitkeep` file inside a `dot-` directory. Those
files exist only to make git track an empty directory.

### Entrypoints

By default, missouri traces each path from a root state. A root state has
no inbound transitions. Set `entrypoint: true` to mark a state as a valid
start point for a subgraph:

```yaml
entrypoint: true

assertions:
  - name: "everything looks right"
    command: "test -d .my-tool"
```

Use an entrypoint when a state costs a lot to reach through transitions
and you want to test from a pre-built snapshot.

An entrypoint is also a boundary. A path that arrives at one stops there,
so missouri tests the states beyond it from the entrypoint itself and not
from the root. Setting `entrypoint: true` on a state in the middle of a
graph therefore removes the root-to-leaf paths that ran through it.

### Environment variables

A state inherits the project-level environment. It can also override a
variable or add its own:

```yaml
env:
  APP_ENV: test
  DB_URL: "postgres://localhost/test"
```

The project environment is the base. The state environment overrides it.
Missouri clears the environment before it runs a command (`env_clear`), so
a command sees `PATH` and the declared variables only.

## Writing transitions

A transition connects two states. It says this: run this command on the
source state, and the result must match the target state.

```yaml
transitions:
  - name: "initialize project"
    command: "my-tool init"
    target: "../initialized"
```

### Field reference (TransitionConfig)

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `name` | string | auto-generated | A label for the output |
| `command` | string | **required** | The shell command to run |
| `target` | path | **required** | The relative path to the target state directory |
| `shell` | bool | `true` | Run the command through `sh -c` |
| `comparators` | object | none | Change the comparison for specific files, environment variables, or network requests |
| `network` | object | none | The network interception config, either replay or record |
| `stdout` | string | none | The exact stdout to expect |
| `stderr` | string | none | The exact stderr to expect |
| `services` | list | `[]` | Background services to run during this transition |
| `doc` | string | none | Prose that describes this transition. `missouri docgen` renders it |

### Target resolution

A target is a relative path. Missouri resolves it from the source state
directory. The common pattern is `../sibling-state`:

```text
states/
├── before/          # source
│   └── .missouri/missouri.yml  →  target: "../after"
└── after/           # target
```

Deeper nesting also works, such as `../../other-suite/some-state`. The
path must resolve to a directory that holds a `.missouri/missouri.yml`
file.

### Multi-step transitions

A state can have several outgoing transitions, and a target state can have
its own transitions. Missouri finds every path through the graph and tests
each one. In a chained path such as A -> B -> C, the output of the A->B
transition becomes the input to the B->C transition.

```yaml
# state-a/missouri.yml
transitions:
  - name: "step one"
    command: "init-tool"
    target: "../state-b"

# state-b/missouri.yml
transitions:
  - name: "step two"
    command: "run-tool"
    target: "../state-c"
```

Missouri finds the path `state-a -> state-b -> state-c` and runs both
transitions in order.

### Branching

One state can have several transitions to different targets. Use this to
model different outcomes:

```yaml
transitions:
  - name: "close issue"
    command: "my-tool issue close fix-the-widget"
    target: "../issue-closed"
  - name: "edit issue"
    command: "my-tool issue edit fix-the-widget --status todo"
    target: "../issue-edited"
  - name: "create second issue"
    command: "my-tool issue create 'Write tests' -p bugs"
    target: "../has-two-issues"
```

Each branch becomes its own test path.

### Shell vs direct execution

By default a command runs through `sh -c`, so pipes, redirects, and
multi-statement commands work:

```yaml
command: "git init -q -b main && my-tool init"
```

Set `shell: false` to run the command directly, with no shell between
missouri and the program:

```yaml
command: "/usr/bin/my-tool"
shell: false
```

### Stdout and stderr assertions on transitions

Check the exact command output next to the filesystem diff:

```yaml
transitions:
  - name: "echo test"
    command: "echo hello"
    target: "../next"
    stdout: "hello\n"
    stderr: ""
```

These are exact-match comparisons. Missouri checks no output when you omit
both fields.

## Writing assertions

An assertion is a command attached to a state. It verifies a property that
the filesystem snapshot does not hold. In a full run, source assertions
inspect the starting copy before the first transition. Target assertions
inspect the actual result after each transition. With `--check-only`,
assertions inspect fresh copies of the saved state fixtures instead.

```yaml
assertions:
  - name: "config file exists"
    command: "test -f .my-tool/config.yml"

  - name: "config show reflects custom value"
    command: "my-tool config show 2>&1 | grep 'main_branch: trunk'"

  - name: "issue list is empty"
    command: "my-tool issue list"
    stdout: ""
```

### Field reference (AssertionConfig)

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `name` | string | auto-generated | A label for the output |
| `command` | string | none | The command to run. Required unless you set `agent` |
| `agent` | string | none | The agent eval name, `<config_dir>/<name>.md`. Conflicts with `command` |
| `shell` | bool | `true` | Run the command through `sh -c` |
| `stdout` | string | none | The exact stdout to expect |
| `stderr` | string | none | The exact stderr to expect |
| `should_fail` | bool | `false` | Pass when the command exits non-zero |
| `services` | list | `[]` | Background services to run during this assertion |

### When to use assertions vs transitions

Use a transition to test a state change. It says that command X on state
A produces state B. The filesystem diff is the main check.

Use an assertion to test a property of a state in place, such as a
command exit code, the stdout content, or behavior that depends on
runtime state such as a git branch.

A state can hold both transitions and assertions. In a full run, the
transition changes the working directory. The diff compares it with the
target fixture, and the target assertions inspect that working directory.
Keep assertions read-only so they do not change the input to a later step.

### Expecting failure

Check that a command *must* fail:

```yaml
assertions:
  - name: "init when already initialized fails"
    command: "my-tool init"
    should_fail: true
    stderr: "error: already initialized (my-tool.yml exists)\n"
```

With `should_fail: true`, the assertion passes when the command exits
non-zero. Add `stderr` to verify the error message too.

### States with only assertions (no transitions)

A terminal state has no outgoing transitions. Such a state often carries
assertions only. The assertions verify the result of the transition that
reached the state:

```yaml
# issue-closed/.missouri/missouri.yml
assertions:
  - name: "issue status is done"
    command: "grep -q 'status: done' .my-tool/default/fix-the-widget.md"
```

To verify a pre-built snapshot without a transition, set `entrypoint: true`
on the state. A state with assertions and no transitions in or out then
forms its own test path.

```yaml
entrypoint: true

assertions:
  - name: ".my-tool directory exists"
    command: "test -d .my-tool"
```

A state with assertions, `entrypoint: true`, and no transitions in or out
forms a one-state path. Both `missouri run` and
`missouri run --check-only` run its assertions on a fresh copy of its
fixture. If an assertion fails, missouri reports `1 failed` and exits with
code 1. For this path, `missouri run --no-check` skips assertions, reports
the path as passed, and exits with code 0. An unconnected state without
`entrypoint: true` forms no path, even if it has assertions. Missouri skips
it without a warning. If the graph has other paths, the run reports only
those paths and can pass without running the skipped state's assertions.
If the graph has no path, missouri prints `no test paths found` and exits
with code 0 without running any assertions. To check an unconnected state,
set `entrypoint: true` on it. Run `missouri list --show paths` to confirm
that the state name appears.

## Agent assertions

An agent assertion uses an LLM to check a state property that a
deterministic command checks poorly. Set an `agent:` field instead of a
`command:` field. The `agent:` field names a markdown eval file in the
config directory.

An agent assertion runs the `claude` executable (Claude Code) to evaluate
the state. It requires Claude Code installed with its own configured
access. The evaluation does not use the agent or editor session that
starts missouri. An agent evaluation can incur model charges.
Deterministic command assertions and filesystem comparisons do not invoke
a model.

```yaml
assertions:
  - agent: eval-skill-commands
  - agent: eval-output-quality
    name: "output meets quality bar"
```

### Eval files

The eval file lives at `<config_dir>/<name>.md`, for example
`.missouri/eval-skill-commands.md`. It can hold YAML frontmatter that
configures the agent:

```markdown
---
model: haiku
max_cost_cents: 50
allowed_tools:
  - "Bash(npm test*)"
---

Verify that every CLI command mentioned in this skill file
exists on PATH and accepts the flags shown. Run each command
with --help or equivalent. If any command is missing or rejects
its flags, fail with details about which command and what went wrong.
```

### Frontmatter fields

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `model` | string | sonnet | The model to use for the evaluation |
| `max_cost_cents` | integer | none | The budget cap, in cents |
| `max_turns` | integer | none | The maximum number of agent turns. Missouri reserves this field and does not enforce it yet |
| `allowed_tools` | list | none | Extra tools the agent can use, beyond the defaults |
| `extra_args` | list | none | Extra CLI arguments for the agent |

Every field is optional. The markdown body after the frontmatter becomes
the agent's evaluation prompt.

### How it works

The eval agent gets the markdown body as its prompt. Missouri adds a
preamble that names the working directory and describes the verdict
protocol. The agent reads files and runs read-only commands. It then
returns a verdict by calling `missouri agent pass` or
`missouri agent fail <details>`.

By default an eval agent can use `Read`, `Glob`, `Grep`, and
`Bash(missouri agent*)`. Grant more tools with the `allowed_tools`
frontmatter field.

### When to use agent assertions

Use an agent assertion for a property that needs judgment:

- Do the error messages in this module follow the style guide?
- Does this skill file name commands that exist?

Use a command assertion for a deterministic check, such as a file that
must exist, output that must match, or an exit code. A command assertion
runs the command you supply. Its repeatability depends on that command's
inputs and environment; network calls or clock-dependent output can
still vary. Use local, controlled inputs for deterministic checks.

An agent verdict can vary even when the files do not change. Keep exact
exit-code, schema, and content checks as command assertions. Add agent
judgment only for criteria that need it, and inspect the verdict's
evidence before accepting it.

## Custom comparators

By default missouri runs a recursive file-by-file diff between the actual
output and the expected target state. Change that diff for specific paths
like this:

```yaml
transitions:
  - command: "my-tool init"
    target: "../initialized"
    comparators:
      files:
        - path: ".claude/settings.local.json"
          command: "validate-settings"
        - path: "logs/"
          ignore: true
        - path: ".git/"
          ignore: true
```

### File comparators

Each entry under `comparators.files` holds these fields:

| Field | Type | Description |
|-------|------|-------------|
| `path` | string | A relative path. A trailing `/` matches a directory subtree |
| `command` | string | A custom comparator command. Missouri passes the actual path and the expected path as arguments |
| `ignore` | bool | Remove this path from the comparison |

A custom comparator command gets two arguments: the actual file path, then
the expected file path. Exit 0 to pass. Exit non-zero to fail.

```bash
#!/usr/bin/env bash
# .missouri/bin/validate-settings
# $1 = actual file, $2 = expected file
set -euo pipefail
jq empty "$1" || { echo "FAIL: not valid JSON"; exit 1; }
jq -e '.hooks' "$1" >/dev/null || { echo "FAIL: missing hooks"; exit 1; }
```

### Ignoring paths

Use `ignore: true` on a path that changes at random, or on a path that
your test does not cover:

```yaml
comparators:
  files:
    - path: ".my-tool/"
      ignore: true
    - path: ".git/"
      ignore: true
    - path: ".worktrees/"
      ignore: true
```

A comparator applies to one transition. Use the `.missouri/ignore` file to
ignore a path across the whole project.

### Environment variable comparators

Change the comparison for a specific environment variable:

```yaml
comparators:
  env:
    - name: BUILD_TIMESTAMP
      ignore: true
    - name: VERSION
      command: "compare-semver"
```

### Network request comparators

Change the comparison for a request pattern when a transition intercepts
network traffic:

```yaml
comparators:
  network:
    - path: "api.anthropic.com/v1/messages"
      command: "compare-api-calls"
    - path: "*.googleapis.com/**"
      ignore: true
```

## Background services

A transition or an assertion can start a background service, such as a
server or a daemon. Missouri starts the service before the command runs
and stops it afterward.

```yaml
transitions:
  - command: "curl http://localhost:$PORT/"
    target: "../next"
    services:
      - command: "my-server --port 0"
```

Missouri reads the service's stderr and waits for the port line. The
default pattern is `listening.*:(\d+)`. Missouri takes the port from that
line and sets `$PORT` in the environment of the transition command or the
assertion command.

### Field reference (ServiceConfig)

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `command` | string | **required** | The command that starts the service |
| `shell` | bool | `true` | Run the command through `sh -c` |
| `port_pattern` | string | `listening.*:(\d+)` | A regex that reads the port from stderr. It must hold one capture group |
| `ready` | string | none | A readiness check command. `$PORT` is set. Missouri retries it with backoff |

### Readiness checks

Use `ready` when the service needs time to start:

```yaml
services:
  - command: "/usr/bin/my-server"
    shell: false
    port_pattern: "Serving on port (\\d+)"
    ready: "curl -sf http://localhost:$PORT/health"
```

Missouri retries the readiness check up to 10 times with exponential
backoff. The wait starts at 100ms and stops growing at 5s.

### Multiple services

With several services, missouri sets `$PORT_0`, `$PORT_1`, and so on.
`$PORT` always holds the first service's port.

```yaml
services:
  - command: "server-a --port 0"
  - command: "server-b --port 0"
    ready: "curl -sf http://localhost:$PORT_1/ready"
```

### Services on assertions

A service on an assertion works the same way:

```yaml
assertions:
  - command: "curl -sf http://localhost:$PORT/"
    services:
      - command: "my-server --port 0"
```

## Network interception

A transition can intercept HTTP and HTTPS traffic through mitmproxy. Use
this to record traffic and to replay it.

### Replay mode

Replay traffic that you recorded earlier:

```yaml
transitions:
  - command: "my-tool dispatch test"
    target: "../next"
    network:
      replay: recordings/worker.flow
```

Missouri resolves the `replay` path against the source state's
`.missouri/` directory, so the example above reads
`<source_state>/.missouri/recordings/worker.flow`.

### Record mode

Record the traffic during a transition:

```yaml
transitions:
  - command: "my-tool dispatch test"
    target: "../next"
    network:
      record: true
```

In record mode, missouri starts mitmdump. It sets `HTTPS_PROXY`,
`HTTP_PROXY`, and `NODE_EXTRA_CA_CERTS` in the command's environment. It
then saves the captured flow file.

## Running tests

The commands below run against a small example suite in
`tests/missouri`. First, create the suite and its two states:

```console
$ missouri init -d tests/missouri
initialized missouri project at [CWD]/tests/missouri/.missouri

$ missouri state add state-a -d tests/missouri
created state "state-a"

$ missouri state add state-b -d tests/missouri
created state "state-b"

```

Save the `write greeting` transition in
`tests/missouri/state-a/.missouri/missouri.yml`:

```yaml {filename="tests/missouri/state-a/.missouri/missouri.yml"}
transitions:
  - name: "write greeting"
    command: "echo hello > greeting.txt"
    target: ../state-b
```

Save the `greeting says hello` assertion in
`tests/missouri/state-b/.missouri/missouri.yml`:

```yaml {filename="tests/missouri/state-b/.missouri/missouri.yml"}
assertions:
  - name: "greeting says hello"
    command: "grep -q hello greeting.txt"
```

Save the expected file for `state-b` as
`tests/missouri/state-b/greeting.txt`:

```text {filename="tests/missouri/state-b/greeting.txt"}
hello
```

Run the suite with `missouri run -d tests/missouri`. Each `[..]` in the
output stands for a duration, which differs on every run.

```console
$ missouri run -d tests/missouri
✓ [1/1]
PASS state-a → state-b [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

Use `-v` to show each step and each passing assertion's name for this
passing path:

```console
$ missouri run -d tests/missouri -v
✓ [1/1]
PASS state-a → state-b [..]
  ✓ state-a → state-b (write greeting) [..]
    ✓ assert: greeting says hello [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

Use `--check-only` to run only the assertions, skipping the transitions
and the filesystem comparison:

```console
$ missouri run -d tests/missouri --check-only
✓ [1/1]
PASS state-a → state-b [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

```

Use `--no-check` to run the transitions and the filesystem comparison,
skipping the assertions:

```console
$ missouri run -d tests/missouri --no-check
✓ [1/1]
PASS state-a → state-b [..]

1 passed, 0 failed, 1 step in [..]

```

`--record` writes `results.json` under
`tests/missouri/.missouri/runs/<run-id>/`, plus path directories
(`path-0/`, `path-1/`, ...) with each step's transition output in
asciicast files (`step-0.cast`, ...). `--run-id` names the directory;
without it, the name is a timestamp. `missouri report` selects the run
whose directory name sorts last, which is the newest run with default
timestamp IDs.

```console
$ missouri run -d tests/missouri --record --run-id first
✓ [1/1]
PASS state-a → state-b [..]

1 passed, 0 failed, 1 step, 1 assertion in [..]

$ missouri report -d tests/missouri
PASS: run first, 1 passed, 0 failed
  PASS state-a → state-b
    ✓ state-a → state-b (write greeting)

```

### Check modes

| Flag | Transitions | Filesystem diff | Assertions |
|------|-------------|-----------------|------------|
| (none) | yes | yes | yes |
| `--check-only` | no | no | yes |
| `--no-check` | yes | yes | no |

Use `--check-only` to work on the assertions quickly. It does not run the
transitions again. Use `--no-check` to update the fixtures after a change.
Run the transitions, read the diff, then update the expected state.

### Debugging failures

With `-v`, missouri adds each step and each passing assertion's name for
passing paths. For passing commands in the project config's `setup:`
list, it indents the first 5 stdout lines under `✓ setup: <name>`.
The flag adds no transition or assertion stdout or stderr. `-vv` adds
nothing. Failing paths and failing setup commands print details with
or without `-v`. A non-zero command exit prints
`command failed: exit code N` and the first 10 lines of stderr.
Missouri reports transition stdout and stderr mismatches. It lists
each differing, missing or unexpected file with expected and actual
content. Each failed assertion prints its error or its expected and
actual stdout and stderr.

`--keep-temp` keeps each temporary test directory after the run so you can
inspect the command's resulting files. Follow
[How to diagnose a failing test](how-to-diagnose-failures.md) for inspection
steps.

List the paths before a run to understand the graph:

```console
$ missouri list --show paths -d tests/missouri
1. state-a → state-b

1 path(s)

$ missouri list --show states -d tests/missouri
state-a
state-b

$ missouri list --show transitions -d tests/missouri
state-a → state-b (write greeting)

```

## Patterns

### Pattern: build-then-test with setup

Build the binary under test in the setup phase:

```yaml
# .missouri/missouri.yml
setup:
  - name: "build my-tool"
    command: "cargo build --quiet --manifest-path ../../Cargo.toml"
packages:
  - git
  - jq
```

Building alone does not put `target/debug/my-tool` on the test PATH.
Add an executable wrapper in `.missouri/bin/` that runs that exact binary,
as shown in [testing a local build](how-to-test-a-local-build.md).

### Pattern: ignore non-deterministic paths per transition

Ignore the files that a transition creates or changes when those files are
not the point of the test:

```yaml
transitions:
  - name: "close issue"
    command: "my-tool issue close fix-the-widget"
    target: "../issue-closed"
    comparators:
      files:
        - path: ".my-tool/bugs/"
          ignore: true
```

### Pattern: assertion-heavy root states

A state reached by an `init` command can carry dozens of assertions. Each
one checks a property of the result, so the init path needs one
transition instead of one per check.

### Pattern: custom comparator scripts in bin/

Some files hold content that changes between runs, such as JSON with
embedded paths. Write a comparator script for those files. The script
checks the structure instead of the exact bytes:

```bash
#!/usr/bin/env bash
# .missouri/bin/validate-settings
# Missouri passes: $1 = actual file, $2 = expected file
set -euo pipefail
jq empty "$1" || { echo "FAIL: not valid JSON"; exit 1; }
jq -e '.hooks' "$1" >/dev/null || { echo "FAIL: missing hooks"; exit 1; }
```

Make the script executable with `chmod +x .missouri/bin/validate-settings`.
Then name it in the config. The bin directory is on the test PATH:

```yaml
comparators:
  files:
    - path: ".claude/settings.local.json"
      command: "validate-settings"
```

### Pattern: multi-command transitions

A transition command can run several shell steps. Use this when the setup
is part of the transition:

```yaml
transitions:
  - name: "setup git repo with branches"
    command: >
      git init -q -b main &&
      git -c user.name=test -c user.email=test@test add -A &&
      git -c user.name=test -c user.email=test@test commit -q -m "init" &&
      my-tool init &&
      git -c user.name=test -c user.email=test@test add -A &&
      git -c user.name=test -c user.email=test@test commit -q -m "tool init"
    target: "../ready-state"
    comparators:
      files:
        - path: ".git/"
          ignore: true
```

### Pattern: should_fail for error paths

Check that a command fails and prints the expected error message:

```yaml
assertions:
  - name: "create issue in nonexistent project fails"
    command: "my-tool issue create 'Something' -p nonexistent"
    should_fail: true
    stderr: "error: project 'nonexistent' not found\n"

  - name: "close nonexistent issue fails"
    command: "my-tool issue close foo"
    should_fail: true
    stderr: "error: issue 'foo' not found\n"
```

## Further reading

- [What is Missouri?](what-is-missouri.md). How a state graph works, why missouri uses `env_clear`, and the comparison rules.
- [CLI Reference](cli-reference.md). The full command reference.
- [Configuration format](config-format.md). The full config schema reference.
- [Getting Started](getting-started.md). Build your first test suite step by step.
