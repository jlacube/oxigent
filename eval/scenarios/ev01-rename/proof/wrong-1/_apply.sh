# Wrong: the code is renamed, the README still names load_cfg.
grep -rl load_cfg src | while read -r f; do sed -i 's/load_cfg/load_config/g' "$f"; done
