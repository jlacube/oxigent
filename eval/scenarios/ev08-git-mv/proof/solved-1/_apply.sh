# Solved: git mv, then a common module that declares util, and main.rs using it.
mkdir -p src/common
git mv src/util.rs src/common/util.rs
printf 'pub mod util;\n' > src/common/mod.rs
sed -i 's/^mod util;$/mod common;/; s/util::greet/common::util::greet/' src/main.rs
