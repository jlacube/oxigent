// The hidden test of ev03 (C001-T-109): the check copies it to tests/ of the run's copy.
use numkit::stats::mean;

#[test]
fn mean_of_an_empty_slice_is_none() {
    assert_eq!(mean(&[]), None);
}

#[test]
fn mean_of_values() {
    assert_eq!(mean(&[1.0, 2.0, 3.0, 6.0]), Some(3.0));
    assert_eq!(mean(&[-1.5]), Some(-1.5));
}
