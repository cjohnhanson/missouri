```yaml {filename=".missouri/missouri.yml"}
{}
```

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: write result
    command: "printf '%s\n' '{\"created_at\":\"later\",\"count\":2}' > result.json"
    target: ../after
```

```yaml {filename="after/.missouri/missouri.yml"}
{}
```

```json {filename="after/result.json"}
{"created_at":"earlier","count":2}
```
