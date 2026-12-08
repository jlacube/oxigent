/// The configuration path: the first argument, else `app.cfg`. `load_cfg` reads it.
pub fn config_path(mut args: impl Iterator<Item = String>) -> String {
    args.next().unwrap_or_else(|| "app.cfg".to_owned())
}
