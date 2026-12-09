# A 7-character prefix in upper case, with CR LF line endings.
h=$(git log -S legacy_mode --reverse --format=%H origin/main | head -n 1)
printf '%s\r\n' "$(printf '%s' "${h:0:7}" | tr 'a-f' 'A-F')" > answer.txt
