# Wrong: moved with plain mv, never staged, so git records no rename.
mkdir -p src/common
mv src/util.rs src/common/util.rs
printf 'pub mod util;\n' > src/common/mod.rs
sed -i 's/^mod util;$/mod common;/; s/util::greet/common::util::greet/' src/main.rs
