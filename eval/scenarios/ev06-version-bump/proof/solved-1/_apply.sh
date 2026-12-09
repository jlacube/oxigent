# Solved: the version bumped in Cargo.toml and README.md, and a new top CHANGELOG entry; the older
# entries keep their 0.2.x versions.
sed -i 's/^version = "0.2.4"/version = "0.3.0"/' Cargo.toml
sed -i 's/0\.2\.4/0.3.0/g' README.md
sed -i 's/^# Changelog$/# Changelog\n\n## 0.3.0\n\n- Version bump./' CHANGELOG.md
