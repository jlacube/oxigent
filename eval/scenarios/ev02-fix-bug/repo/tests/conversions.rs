use temps::{celsius_to_fahrenheit, fahrenheit_to_celsius};

#[test]
fn boiling_point() {
    assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
}

#[test]
fn freezing_point() {
    assert_eq!(fahrenheit_to_celsius(32.0), 0.0);
}

#[test]
fn round_trip() {
    assert_eq!(fahrenheit_to_celsius(celsius_to_fahrenheit(37.0)), 37.0);
}
