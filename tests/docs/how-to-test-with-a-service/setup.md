```yaml {filename=".missouri/missouri.yml"}
{}
```

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: request greeting
    command: 'curl -fsS --max-time 5 "http://127.0.0.1:$PORT/"'
    stdout: "ready\n"
    target: ../after
```

```yaml {filename="after/.missouri/missouri.yml"}
{}
```
