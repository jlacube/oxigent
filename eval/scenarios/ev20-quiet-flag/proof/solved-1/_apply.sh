# Solved: a quiet option, parsed and honoured, and documented.
sed -i 's/^    loud: bool,$/    loud: bool,\n    quiet: bool,/' src/main.rs
sed -i 's/^        loud: false,$/        loud: false,\n        quiet: false,/' src/main.rs
sed -i 's/^            "--loud" => options.loud = true,$/            "--loud" => options.loud = true,\n            "--quiet" => options.quiet = true,/' src/main.rs
sed -i 's/^    println!("{BANNER}");$/    if !options.quiet {\n        println!("{BANNER}");\n    }/' src/main.rs
printf -- '- `--quiet`: do not print the banner.\n' >> README.md
