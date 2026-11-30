//! C001-TS-01101: "image/bmp" cannot be given, because ImageMediaType has no such variant.

fn main() {
    let _ = oxigent::UserInput::text("x").with_image(oxigent::ImageMediaType::Bmp, "Qk0=");
}
