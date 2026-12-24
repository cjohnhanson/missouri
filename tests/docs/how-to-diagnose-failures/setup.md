```yaml {filename=".missouri/missouri.yml"}
{}
```

```yaml {filename="clean/.missouri/missouri.yml"}
transitions:
  - name: create output
    command: "printf 'hello\n' > output.txt"
    target: ../built
```

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: output contains hello
    command: cat output.txt
    stdout: "hello\n"
```

```text {filename="built/output.txt"}
goodbye
```


