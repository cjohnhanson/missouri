# missouri

missouri tests command-line programs by comparing the files a command produces with a saved directory. Connect commands into paths to test sequences and alternative outcomes.

## Highlights

- Keep expected files in their own folders in the repository.
- Check command success or failure, exact output, and file contents.
- Run independent paths in temporary directories. Host commands retain access to your files and network; use trusted programs and fixtures.

## Installation

The command is `missouri`, whichever package you install.

| Package manager | Package | Command |
| --- | --- | --- |
| Homebrew | cjohnhanson/tap/missouri | `brew install cjohnhanson/tap/missouri` |
| Cargo | missouri | `cargo install --locked missouri` |
| uv | msri | `uv tool install msri` |
| npm | @cjohnhanson/msri | `npm install -g @cjohnhanson/msri` |

[Releases](https://github.com/cjohnhanson/missouri/releases) also provide prebuilt archives for macOS and Linux on Intel and ARM, and `.deb` files for amd64 and arm64. Cargo installation requires Rust 1.88 or newer and a C compiler.

Archives include the executable, man pages, README, and license. There is no Windows build.

On Debian or Ubuntu, pass the downloaded `.deb` file to `sudo dpkg -i`.

To run without a persistent installation, use either command:

```sh
uvx msri run
npx @cjohnhanson/msri run
```

To build from source:

```sh
git clone https://github.com/cjohnhanson/missouri
cd missouri
cargo build --release
./target/release/missouri --version
```

## Example

This suite has a starting state, `clean`, and an expected state, `built`.
No project configuration file is needed; `built/.missouri/missouri.yml` can be empty.

```text
clean/                  # starting state (empty project)
  .missouri/
    missouri.yml        # transitions: [{command: "echo hello > out.txt", target: ../built}]
built/                  # expected state after command
  .missouri/
    missouri.yml
  out.txt               # file that should exist: contains "hello"
```

```console
$ missouri run
✓ [1/1]
PASS clean → built [..]

1 passed, 0 failed, 1 step in [..]

```

`[..]` represents elapsed time. Changing the expected file to `goodbye` makes this test fail.

## Documentation

- [Getting started](https://missouri.eng.rip/getting-started/): build a first suite.
- [States and paths](https://missouri.eng.rip/what-is-missouri/): understand the testing model.
- [Test-writing guides](https://missouri.eng.rip/writing-tests/): test local builds, add cases, compare changing output, use services and agent checks, diagnose failures, and run in CI.
- [Configuration](https://missouri.eng.rip/config-format/): look up fields and limits.
- [CLI reference](https://missouri.eng.rip/cli-reference/): look up commands.

`missouri docs` lists the pages bundled with the installed program. `missouri docs writing-tests` prints the guide index in a terminal.

## Contributing

Read `CONTRIBUTING.md` in the repository for development checks and the pull-request process.

## License

MIT.
