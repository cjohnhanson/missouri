```yaml {filename=".missouri/missouri.yml"}
{}
```

```yaml {filename="clean/.missouri/missouri.yml"}
transitions:
  - name: write instructions
    command: "printf 'Input: note.txt. Run: my-tool note.txt. Success: output.txt exists.\n' > instructions.txt"
    target: ../built
```

```yaml {filename="built/.missouri/missouri.yml"}
assertions:
  - name: instructions exist
    command: test -f instructions.txt
```
