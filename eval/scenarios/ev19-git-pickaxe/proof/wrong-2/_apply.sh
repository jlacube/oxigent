# Wrong: the latest commit touching legacy_mode instead of the first.
git log -S legacy_mode --format=%H origin/main | head -n 1 > answer.txt
