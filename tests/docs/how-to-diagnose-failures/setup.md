<!-- A suite like the getting-started one at its failing step: the transition writes hello, the built state expects goodbye. -->

```console
$ missouri init
initialized missouri project at [CWD]/.missouri

$ missouri state add clean
created state "clean"

$ missouri state add built
created state "built"

```

```yaml {filename="clean/.missouri/missouri.yml"}
transitions:
  - name: "create output"
    command: "echo hello > output.txt"
    target: ../built
```

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: "output contains hello"
    command: "grep -qx hello output.txt"
```

```text {filename="built/output.txt"}
goodbye
```

