/// The settings read from a `key=value` file.
pub struct Config {
    pub name: String,
    pub level: u8,
}

/// Reads the configuration at `path`; a missing file or key gives the defaults.
pub fn load_cfg(path: &str) -> Config {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut cfg = Config {
        name: "default".to_owned(),
        level: 1,
    };
    for line in text.lines() {
        match line.split_once('=') {
            Some(("name", v)) => cfg.name = v.trim().to_owned(),
            Some(("level", v)) => cfg.level = v.trim().parse().unwrap_or(1),
            _ => {}
        }
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::load_cfg;

    #[test]
    fn missing_file_gives_the_defaults() {
        assert_eq!(load_cfg("no-such-file.cfg").level, 1);
    }
}
