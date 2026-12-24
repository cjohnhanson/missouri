```yaml {filename="tests/missouri/.missouri/missouri.yml"}
{}
```

```yaml {filename="tests/missouri/clean/.missouri/missouri.yml"}
transitions:
  - name: create output
    command: "check-list-failure && printf 'hello\n' > output.txt"
    target: ../built
```

```yaml {filename="tests/missouri/built/.missouri/missouri.yml"}
{}
```

```text {filename="tests/missouri/built/output.txt"}
hello
```

```sh {filename="ci/list-fails/missouri"}
#!/bin/sh
case "$1" in
    list) printf '1 path(s)\n'; exit 2 ;;
    run) printf 'run reached\n' ;;
    *) exit 99 ;;
esac
```

```sh {filename="tests/missouri/.missouri/bin/check-list-failure"}
#!/bin/sh
set -eu
cd "$(dirname "$0")/../../../.."
if output=$(PATH="$PWD/ci/list-fails:$PATH" sh ci/test-missouri.sh tests/missouri 2>&1); then
    exit 1
fi
test -z "$output"
```

```console
$ chmod +x ci/list-fails/missouri tests/missouri/.missouri/bin/check-list-failure

```

