# Wrong: renamed everywhere except one call site, so the crate does not build.
grep -rl load_cfg . | while read -r f; do sed -i 's/load_cfg/load_config/g' "$f"; done
sed -i 's/config::load_config(&path)/config::load_cfg(\&path)/' src/main.rs
