# Solved: a clean function indented with tabs, wired into the case.
sed -i 's/^case /clean() {\n\trm -rf out\n\techo "removed out\/"\n}\n\ncase /' scripts/build.sh
sed -i 's/^  build) build ;;$/  build) build ;;\n  clean) clean ;;/' scripts/build.sh
