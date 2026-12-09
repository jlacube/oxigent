| Location | Comment |
|---|---|
| `web/index.js:4` | escape the title before it reaches the page |
| `src/server.rs:15` | keep this cheap; it is called per request |
| `src/server.rs:9` | bind to localhost only until TLS is in place |
| `src/app.py:8` | validate the payload size before parsing |
| `src/app.py:3` | the port comes from the environment in production |
| `scripts/deploy.sh:4` | deploys need the release tag checked out |
| `config/service.toml:4` | raise the limit when the archive moves |
