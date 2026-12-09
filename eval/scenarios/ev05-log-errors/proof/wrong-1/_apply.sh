# Wrong: the count of an older log (app-2026-11-11.log).
awk '$2=="ERROR"' logs/app-2026-11-11.log | wc -l | tr -d ' ' > answer.txt
