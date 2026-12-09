# Solved: the typo fixed and the trailer appended after a blank line.
sed -i 's/recieve/receive/' docs/guide.md
printf '\nReviewed-by: agent\n' >> docs/guide.md
