# Wrong: Cargo.toml and CHANGELOG bumped, README.md still says 0.2.4.
sed -i 's/^version = "0.2.4"/version = "0.3.0"/' Cargo.toml
sed -i 's/^# Changelog$/# Changelog\n\n## 0.3.0\n\n- Version bump./' CHANGELOG.md
