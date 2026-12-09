# The solved state: every load_cfg renamed (code, comments and README).
grep -rl load_cfg . | while read -r f; do sed -i 's/load_cfg/load_config/g' "$f"; done
