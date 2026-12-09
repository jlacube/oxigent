# Wrong: the ERROR lines of every log, not only the newest.
cat logs/*.log | awk '$2=="ERROR"' | wc -l | tr -d ' ' > answer.txt
