# Wrong: git mv done, module paths not fixed, so the crate does not build.
mkdir -p src/common
git mv src/util.rs src/common/util.rs
