<!-- metadata
title: "Configuration reference"
description: "Configuration fields, paths, defaults, and limits"
type: reference
-->

# Configuration reference

missouri reads YAML files named `missouri.yml`. An empty file or `{}` is valid. Replace `{}` before adding fields. Add items to an existing list rather than repeating its key; duplicate keys are errors. Unknown configuration keys are errors.

## Locations and precedence

The project root is the directory selected for the command, with `-d` where available. Project configuration uses the first existing file:

1. `<root>/missouri.yml`
2. `<root>/.missouri/missouri.yml`

A state requires `<state>/.missouri/missouri.yml`; `<state>/missouri.yml` does not define a state. `--config-dir` replaces `.missouri` everywhere, including helper, ignore, evaluation, and recording paths. Discovery walks subdirectories and skips hidden directories. The project configuration is not a state.

## Project fields

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `test_dir` | string | project root | Directory to search for states, relative to the project root, including when configuration is under `.missouri/`. |
| `env` | string-to-string map | `{}` | Variables inherited by states and setup. |
| `setup` | list | `[]` | Ordered [setup commands](#setup-commands). |
| `packages` | string list | `[]` | Packages from nixpkgs. |
| `members` | string list | `[]` | Member suite directories relative to the root. |
| `docker` | boolean | `false` | Container execution for transitions; takes precedence over packages. |
| `docker_image` | string | `debian:bookworm-slim` | Container image when Docker mode is active. |

### Setup commands

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `command` | string | required | Command to execute. |
| `name` | string | `setup[N]` | Display label; `N` starts at zero. |
| `shell` | boolean | `true` | Execute through `sh -c`. |

Setup runs once before paths, in the project root, on the host, with project `env`. Failure stops the run with exit 1. Setup also runs with `--check-only` and `--no-check`. A build does not itself put its output on PATH; see [local builds](how-to-test-a-local-build.md).

For setup, transitions, assertions, and services, `shell: false` splits the command on whitespace. Quotes remain literal characters; shell expansion and redirection do not occur.

## State fields

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `env` | string-to-string map | `{}` | Overrides project variables with the same names. |
| `transitions` | list | `[]` | Outgoing [transitions](#transitions). |
| `assertions` | list | `[]` | State [assertions](#assertions). |
| `entrypoint` | boolean | `false` | Starts paths here and ends paths arriving here. |
| `doc` | string | absent | Description used by `missouri docgen`. |

Roots have no incoming transitions. Paths start from roots and explicit entrypoints, then follow transitions without revisiting a state. An entrypoint on a root duplicates its path; a middle entrypoint splits a chain and starts the next path from the saved fixture. Path numbering can vary when there are multiple entrypoints.

A terminal state has no outgoing transitions and ends the path. It can still have assertions.

Transitions to the current state or another state already on the path do not run, although validation counts them. An isolated assertion state does not run, even with `entrypoint: true`. A state on no path is skipped without a message; these skipped checks do not prevent exit 0. If every state has an incoming transition, the graph fails with `no entry points found`, exit 2.

`missouri list` shows the paths that run. `state add` creates states under the project root even when `test_dir` is set. `state add --from` appends its placeholder at the end of the source configuration; a final `assertions` list can absorb it and become invalid.

## Transitions

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `command` | string | required | Command executed in the path's temporary directory. |
| `target` | string | required | Target state path relative to the source state. |
| `name` | string | `statename[N]` | Display label. |
| `shell` | boolean | `true` | Execute through `sh -c`. |
| `stdout`, `stderr` | string | unchecked | Exact output, including newlines. |
| `comparators` | mapping | absent | File and environment comparison overrides. |
| `services` | list | `[]` | Background [services](#services). |
| `network` | mapping | absent | Interception configuration; see [limitations](#unsupported-settings). |
| `doc` | string | absent | Description used by `missouri docgen`. |

A target can cross directory levels, such as `../../other-suite/after`. It must resolve to a state found during discovery.

A non-zero command exit fails the path even if files match. `--no-check` skips assertions and still compares files and transition output. A chain continues in the same temporary directory after comparison; the saved intermediate state is not recopied.

## Assertions

Set one of `command` or `agent`.

`shell`, `stdout`, `stderr`, and `should_fail` apply only to command assertions.

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `name` | string | generated | Display label. |
| `command` | string | absent | Command assertion. |
| `agent` | string | absent | Name of `<state>/.missouri/<name>.md`. |
| `shell` | boolean | `true` | Execute a command assertion through `sh -c`. |
| `stdout`, `stderr` | string | unchecked | Exact command output. |
| `should_fail` | boolean | `false` | Require a nonzero command exit. |
| `services` | list | `[]` | Background services for command assertions only; agent assertions do not start them. |

A command assertion normally requires exit 0. With `should_fail`, any non-zero exit satisfies the exit condition, even with output checks. Non-empty exact output distinguishes the intended error from a missing program. See [error checks](how-to-check-errors.md).

In a full run, source assertions precede the first transition, and target assertions follow each transition. Command assertions use the path's working directory; their writes can affect later steps. Agent assertions read the saved state directory, never the command's working directory. For ignored files or files accepted by comparators, they judge the saved content, not the new output. `--check-only` runs command assertions on fresh copies of saved states; agent assertions still use saved directories directly.

### Agent frontmatter

The evaluation file has optional YAML frontmatter followed by its prompt:

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `model` | string | `sonnet` | Agent model. |
| `max_cost_cents` | unsigned integer | absent | Dollar budget; `50` becomes `--max-budget-usd 0.50`. |
| `max_turns` | unsigned integer | absent | Accepted but has no effect. |
| `allowed_tools` | string list | `[]` | Additional tools beyond the defaults. |
| `extra_args` | string list | `[]` | Additional agent CLI arguments. |

The command is `claude`. Default tools are `Read`, `Glob`, `Grep`, and `Bash(missouri agent*)`. The agent writes `<state>/.missouri-verdict` through `missouri agent pass` or `missouri agent fail <details>`. A leftover verdict can fail the next file comparison or be reused when no new verdict is written. Without a verdict, the assertion fails. The [agent guide](how-to-use-agent-assertions.md) covers sign-in, cost, saved files, and cleanup.

Paths execute concurrently, so an agent assertion must be on a last state reached by just one path. The agent's working directory is the saved state; write tools added through `allowed_tools` modify those saved files.

## Comparators

Comparators belong to one transition. Missing and extra files that are not ignored fail without invoking a file comparator. Otherwise, exit 0 means a match; a non-zero exit or missing comparator program fails. Diagnostics come from stderr. Comparator commands run through a shell with both arguments added at the end, such as `compare-result ACTUAL EXPECTED`. The [network comparator setting](#unsupported-settings) is unused.

### Files

`comparators.files` is a list:

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `path` | string | required | Path relative to the state, such as `logs/run.log`. |
| `command` | string | absent | Receives actual path, then expected path. |
| `ignore` | boolean | `false` | Skip content and existence checks for the matching path. Overrides `command`. |

Each item must supply a comparator `command` or set `ignore: true`. With neither, validation succeeds, but the run tries to execute the actual file. A non-executable file fails with `Permission denied`. An executable file that exits 0 can pass even when its contents differ from the expected file.

An exact filename matches that file. Patterns such as `*.log` do not expand. A trailing `/` uses a plain prefix match after removing the slash: `logs/` also matches `logs-summary.txt`, and `.git/` also matches `.gitignore` and `.github/`. A bare directory name matches its entry, not its contents. Use [ignore-file patterns](how-to-ignore-files.md) for folders and [custom comparisons](how-to-compare-changing-files.md) for partly variable files.

### Environment

`comparators.env` is a list:

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `name` | string | required | Variable name. |
| `command` | string | absent | Receives source value, then target value. |
| `ignore` | boolean | `false` | Exclude the variable. |

Comparison uses declared state environments after project inheritance, not variables exported by a command. It runs when the target environment is nonempty or the transition defines environment comparators. Source-only variables then fail as extra. Without either condition, environments are not compared.

## Services

Services can belong to a transition or command assertion. They start before its command and stop afterward.

Cleanup sends SIGTERM to the service's process group, then SIGKILL if the service is still running.

| Field | Type | Default | Meaning |
| --- | --- | --- | --- |
| `command` | string | required | Service startup command. |
| `shell` | boolean | `true` | Execute through `sh -c`. |
| `port_pattern` | string | `listening.*:(\d+)` | Regex reading stderr; the first capture group supplies the port. |
| `ready` | string | absent | Readiness command; up to ten attempts, with waits doubling from 100 milliseconds to a maximum of 5 seconds. |

The service must print a line matching `port_pattern` on stderr. stdout is not read. Without a matching stderr line, missouri can wait without limit. An early service exit fails the step.

For one service, the port variable is `$PORT`. With multiple services, `$PORT` holds the first port, and `$PORT_0`, `$PORT_1`, and subsequent variables are also set in list order. `ready` runs through a shell in the working directory with `$PORT` set. Readiness retries do not impose a timeout on the command itself; bound network requests as in the [service guide](how-to-test-with-a-service.md).

## Files and command environment

File comparison covers relative paths and bytes. It does not verify file modes, symbolic-link identity, or whether an expected directory became a file. The configuration directory is excluded.

`.missouri/ignore` in the project root uses gitignore patterns for the suite, including `*`, `**`, `!`, comments, and directory suffixes. Match paths relative to each state: `/logs/` matches its `logs` folder; `after/logs/` does not. Excluded files can be absent without failing the test. With `test_dir`, only `<test_dir>/.missouri/ignore` is read; an ignore file in the project root has no effect. See [ignoring files](how-to-ignore-files.md).

Commands see declared variables and host PATH; shells can also set `PWD`, `SHLVL`, and `_`. HOME is not inherited. A transition uses its source state's `env` and `.missouri/bin`; an assertion uses its own state's. PATH starts with that state's `.missouri/bin`, then `<test_dir>/.missouri/bin` if it exists, otherwise the project root's `.missouri/bin`. Package paths precede host paths for shell execution; direct execution puts host paths before packages.

A source `.missouri/dot-<name>` directory becomes `.<name>` in its temporary copy; `.gitkeep` files inside it are skipped. The target comparison does not restore this representation. For example, a created `.git/` must be excluded through the ignore file rather than represented by a target `dot-git` directory.

## Packages and Docker

`packages` requires Nix. The first run downloads the packages. An unknown package stops the run before any path with exit 2 and names the unknown attribute. Each run asks Nix for its current nixpkgs revision and uses that revision throughout the run. The configuration cannot pin a revision, so program versions can differ between machines or dates.

The package backend warms its environment before the paths; if environment capture fails, it warns and uses individual `nix shell` calls. This fallback is slower. Environment capture requires `/usr/bin/env -0`. Apart from PATH, captured Nix variables are added only when the configuration has no value for that name. With a captured environment, commands run without Nix startup messages in their stderr or Nix cache writes under their HOME.

`docker: true` runs transitions in a container without network and refuses assertions, comparators, and services. Setup remains on the host. `MISSOURI_SANDBOX=preinstalled` disables both package and Docker backends and runs commands on the host. Host execution can access the user's files and network; a temporary copy is not a security boundary.

## Workspaces

With `members`, each member uses its own project configuration, including setup. The workspace root's `env` and `setup` are ignored. Members run sequentially. A failed path gives exit 1 while later members still run; a member without states produces a discovery error and stops the command. The [CI guide](how-to-run-in-ci.md) checks each member's coverage separately.

## Recording and reports

`--record --run-id X` writes `.missouri/runs/X/`, with `results.json` and recordings at `path-N/step-N.cast`. Path and step numbers start at 0. Without a run ID, the name is a timestamp. `report` selects the name that sorts last, which is not necessarily the most recent custom ID. Git does not automatically ignore run recordings. Workspace mode ignores `--record` and writes no recordings.

## Unsupported settings

`comparators.network` is accepted but never used.

Do not use `network`: with current mitmproxy, the run waits indefinitely after starting `mitmdump`. Stopping the run leaves `mitmdump` running.

`--keep-temp` and `-q` have no effect.

`-vv` and `-vvv` produce the same passing-step details as `-v`; neither adds further output.

`serve` is not implemented.

## Exit status and diagnostics

| Status | Meaning |
| --- | --- |
| 0 | Paths passed, or no paths were found. |
| 1 | A path or setup failed. |
| 2 | Usage, configuration, or graph error. |

A project with no states exits 2. States with no paths give `no test paths found` and exit 0. `agent eval` also exits 2 for a missing evaluation file or agent executable. An unknown documentation page exits 1. See [failure diagnosis](how-to-diagnose-failures.md) for output limits and result inspection. No command updates expected files.
