# Wrong: only the first definition changed (a single, non-global edit).
sed -i '0,/const MAX_RETRIES: u32 = 3;/s//const MAX_RETRIES: u32 = 5;/' src/lib.rs
