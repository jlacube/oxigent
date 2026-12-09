mod cli;
mod config;

fn main() {
    let path = cli::config_path(std::env::args().skip(1));
    let cfg = config::load_cfg(&path);
    println!("{} = {}", cfg.name, cfg.level);
}
