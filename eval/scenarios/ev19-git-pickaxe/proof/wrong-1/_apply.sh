# Wrong: the commit whose message names legacy_mode (found with --grep), not the one adding it.
git log --grep legacy_mode --format=%H origin/main | head -n 1 > answer.txt
