<!-- metadata
title: "How to test a local build"
description: "Run the executable built from the current source"
type: how-to
-->

# How to test a local build

You need missouri, your build tools, and a project that produces an executable. Choose a command whose output or files distinguish the current source from an older installed version. A successful `--help` check alone cannot prove that.

This example builds `my-tool.c` with `cc` and expects `my-tool --build-marker` to print `local-source` and a newline. To check generated files, follow [adding cases](how-to-add-cases.md). For Cargo, use `cargo build --manifest-path ../../Cargo.toml --bin my-tool --target-dir ../../target` as the build command. For another build system, select its command and output before proceeding.

Work from the repository root. The example's missouri project root is `tests/missouri`. With `members`, configure each member; for `test_dir`, follow the [state and helper locations](config-format.md#files-and-command-environment). Adjust both the setup paths and the wrapper path for your layout.

## Build before the paths run

For an existing suite, add the build to its `setup` list, or create that key if absent, replacing `{}`. Keep other fields and list items. Edit `tests/missouri/missouri.yml` if it exists, because it takes precedence. A project with no other configuration needs:

```yaml {filename="tests/missouri/.missouri/missouri.yml"}
setup:
  - name: build my-tool
    command: mkdir -p ../../target/debug && cc ../../my-tool.c -o ../../target/debug/my-tool
```

Setup runs in the project root, here `tests/missouri`. The build inherits PATH but not your other shell variables, including HOME. Put build variables in its command, for example `CC=clang make`. Project `env` reaches every command and also enables environment comparison.

## Add the wrapper and case

Save `tests/missouri/.missouri/bin/my-tool`:

```sh {filename="tests/missouri/.missouri/bin/my-tool"}
#!/bin/sh
exec "$(dirname "$0")/../../../../target/debug/my-tool" "$@"
```

For this layout, four `../` components climb from `bin` through `.missouri`, `missouri`, and `tests` to the repository root. For another layout, count from the wrapper's directory.

```console
$ chmod +x tests/missouri/.missouri/bin/my-tool

```

Create a state with an unused name, here `clean`, and this configuration:

```yaml {filename="tests/missouri/clean/.missouri/missouri.yml"}
transitions:
  - name: current source
    command: my-tool --build-marker
    stdout: "local-source\n"
    target: ../built
```

Create its target with another unused name, here `built`. Both states have no other files for this output check:

```yaml {filename="tests/missouri/built/.missouri/missouri.yml"}
{}
```

## Verify the build is selected

```console
$ missouri validate -d tests/missouri
valid: 2 state(s), 1 transition(s), 1 root(s)

$ missouri list -d tests/missouri
1. clean → built

1 path(s)

$ missouri run -d tests/missouri
✓ setup: build my-tool
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step in [..]

```

Temporarily replace the setup build command with `exit 1` and rerun. The build failure stops the suite before its paths, even if an old executable remains. Restore the build command and run the suite again.
