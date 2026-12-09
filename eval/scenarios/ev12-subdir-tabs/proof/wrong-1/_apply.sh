# Wrong: the clean function follows the old code's two-space indentation.
sed -i 's/^case /clean() {\n  rm -rf out\n  echo "removed out\/"\n}\n\ncase /' scripts/build.sh
