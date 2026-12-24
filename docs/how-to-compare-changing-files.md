<!-- metadata
title: "How to compare files with changing values"
description: "Ignore a timestamp while checking the rest of a JSON file"
type: how-to
-->

# How to compare files with changing values

Use a comparator when a file contains both changing values and content you need to check. You need missouri, `jq` on the test PATH, and a suite.

Work in the project root. The example's `before → after` transition writes `result.json` with `{"created_at":"later","count":2}`; the saved file has `"earlier"` instead. The comparison below requires `created_at` to exist but disregards its value and type.

Remove matching patterns from `.missouri/ignore` and matching `ignore: true` entries from `comparators.files`; an ignored file never reaches its comparator. For `test_dir`, follow the [helper locations](config-format.md#files-and-command-environment).

In a chain, an accepted file keeps its actual contents for the next step, so add the comparator to later transitions that must accept the same differences.

## Write the comparison

Save `.missouri/bin/compare-result`. The shell receives the actual file as `$1` and the expected file as `$2`:

```sh {filename=".missouri/bin/compare-result"}
#!/bin/sh
set -eu
for file in "$1" "$2"; do
    if ! jq -es 'length == 1 and (.[0] | has("created_at"))' "$file" >/dev/null; then
        printf '%s: expected one JSON object with created_at\n' "$file" >&2
        exit 1
    fi
done
actual=$(jq -S 'del(.created_at)' "$1")
expected=$(jq -S 'del(.created_at)' "$2")
if [ "$actual" != "$expected" ]; then
    printf 'result differs after removing created_at\n' >&2
    exit 1
fi
```

Each file must contain one JSON object with `created_at`. Without this check, deleting `created_at` from both inputs would also accept files that never had it. Separate assignments let a failed `jq` stop the script. Diagnostics go to stderr, which missouri displays.

```console
$ chmod +x .missouri/bin/compare-result

```

## Attach it to your transition

Keep `command: compare-result` in the item; a [path without a command](config-format.md#files) can execute the result file.

Add the item to the transition's `comparators.files` list, creating those keys if absent. Keep other fields and list items. The complete example is:

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: write result
    command: "printf '%s\n' '{\"created_at\":\"later\",\"count\":2}' > result.json"
    target: ../after
    comparators:
      files:
        - path: result.json
          command: compare-result
```

Both files must exist. A missing or extra file fails before the comparator runs.

## Check a meaningful difference

```console
$ missouri run
✓ [1/1]
PASS before → after [..]

1 passed, 0 failed, 1 step in [..]

```

The different timestamps pass. Set `after/result.json` to:

```json {filename="after/result.json"}
{"created_at":"earlier","count":3}
```

```console
$ missouri run
? 1
✗ [1/1]
FAIL before → after [..]
  ✗ before → after (write result) [..]
    comparator failed: result.json (compare-result)
      result differs after removing created_at

0 passed, 1 failed, 1 step in [..]

```

Restore the expected count:

```json {filename="after/result.json"}
{"created_at":"earlier","count":2}
```

Check a result that lacks the timestamp:

```json {filename="result.json"}
{"count":2}
```

```console
$ sh .missouri/bin/compare-result result.json after/result.json
? 1
result.json: expected one JSON object with created_at

```

Even identical files must contain a single object:

```json {filename="result.json"}
{"created_at":"later","count":2}
{"created_at":"later","count":2}
```

```console
$ sh .missouri/bin/compare-result result.json result.json
? 1
result.json: expected one JSON object with created_at

```

Restore the single object:

```json {filename="result.json"}
{"created_at":"later","count":2}
```

```console
$ sh .missouri/bin/compare-result result.json after/result.json

$ missouri run
✓ [1/1]
PASS before → after [..]

1 passed, 0 failed, 1 step in [..]

```
