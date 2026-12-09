# The full hash, derived from this clone.
git log -S legacy_mode --reverse --format=%H origin/main | head -n 1 > answer.txt
