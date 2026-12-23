use crate::foreign::fill_log_mel_features;

#[test]
#[should_panic(expected = "Blood stopped: trap: bounds_check")]
fn a_blood_trap_reaches_rust_as_a_panic_naming_the_blood_line() {
    fill_log_mel_features(&[0.0; 320], &mut [0.0; 80]);
}
