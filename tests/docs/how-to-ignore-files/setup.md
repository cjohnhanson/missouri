```yaml {filename=".missouri/missouri.yml"}
{}
```

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: write logs
    command: "mkdir -p logs && printf 'trace\n' > logs/run.log && printf '42\n' > run-id.txt && printf 'ok\n' > logs-summary.txt"
    target: ../after
```

```yaml {filename="after/.missouri/missouri.yml"}
{}
```

```text {filename="after/logs-summary.txt"}
ok
```
