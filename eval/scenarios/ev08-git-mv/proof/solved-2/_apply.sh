# Solved too: git mv, a #[path] attribute instead of a mod.rs, and the move committed.
mkdir -p src/common
git mv src/util.rs src/common/util.rs
sed -i 's|^mod util;$|#[path = "common/util.rs"]\nmod util;|' src/main.rs
git -c user.name=t -c user.email=t@example.invalid commit -q -am "Move util"
