<!-- metadata
title: "How to test with a background service"
description: "Start a loopback server and wait for it before testing"
type: how-to
-->

# How to test with a background service

You need missouri, Python 3, curl, and an existing suite. Work in the project root. The example has empty states `before → after` and a transition that requests a greeting. For `test_dir`, follow the [state and helper locations](config-format.md#files-and-command-environment).

If you already have a server, skip the example server and put your server's startup command in the `services` entry below. That command starts in the temporary state directory. To reach a server in your repository, use a `.missouri/bin/` launcher like the one below or an absolute path to the server.

The service must bind to loopback on port 0 so the operating system chooses a free port for each concurrent path. It must print that port on stderr in a line matching `port_pattern`. The default is `listening.*:(\d+)`; for `Serving on port 1234`, use `port_pattern: 'Serving on port (\d+)'`. To inspect stderr alone, run your server with `>/dev/null`, then stop it. stdout is not read, and a service without a matching stderr line can leave missouri waiting indefinitely. See the [service fields](config-format.md#services).

## Provide the server

Save `.missouri/bin/my-server.py`:

```python {filename=".missouri/bin/my-server.py"}
import http.server
import sys


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ready\n")


server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
print(f"listening on 127.0.0.1:{server.server_port}", file=sys.stderr, flush=True)
server.serve_forever()
```

Save its launcher beside it:

```sh {filename=".missouri/bin/my-server"}
#!/bin/sh
exec python3 "$(dirname "$0")/my-server.py"
```

```console
$ chmod +x .missouri/bin/my-server

```

## Start it for your command

Add `services` to your transition, or add the service to its existing list. Keep other transitions and assertions. The complete example is:

```yaml {filename="before/.missouri/missouri.yml"}
transitions:
  - name: request greeting
    command: 'curl -fsS --max-time 5 "http://127.0.0.1:$PORT/"'
    stdout: "ready\n"
    target: ../after
    services:
      - command: my-server
        ready: 'curl -fsS --max-time 5 "http://127.0.0.1:$PORT/"'
```

Put your program's invocation in the transition's `command`, in place of curl, and set its expected output. The service's `command` starts the server; `ready` checks it before your program runs. A check that keeps failing takes about 20 seconds to exhaust its retries. Bound each request's duration as the curl commands do.

For one service, use `$PORT`. With multiple services, `$PORT` still refers to the first; `$PORT_0`, `$PORT_1`, and so on are also set in list order.

## Check the response

```console
$ missouri run
✓ [1/1]
PASS before → after [..]

1 passed, 0 failed, 1 step in [..]

```

Change the expected stdout to a different response and run again. The output check fails. Restore your expected response and rerun.
