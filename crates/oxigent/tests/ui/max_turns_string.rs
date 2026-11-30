//! C001-TS-01096: the string "5" passed to the max-turns setter is rejected with a type mismatch.

fn main() {
    let _ = oxigent::Options::builder().max_turns("5");
}
