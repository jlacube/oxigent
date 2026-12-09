# cfgtool

Prints the name and level of a `key=value` configuration file.

```rust
let cfg = config::load_cfg("app.cfg");
```

`load_cfg` falls back to the defaults when the file or a key is missing.
