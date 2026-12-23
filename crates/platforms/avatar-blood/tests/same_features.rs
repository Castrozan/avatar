use avatar_listening::mel::MelFeatures;
use proptest::prelude::*;

const LARGEST_ROUNDING_DIFFERENCE: f32 = 1e-6;

fn frames_of(features: Option<&MelFeatures>) -> Option<usize> {
    features.map(|found| found.frames)
}

fn values_of(features: Option<MelFeatures>) -> Vec<f32> {
    features.map(|found| found.values).unwrap_or_default()
}

fn agree(blood: f32, rust: f32) -> bool {
    (blood - rust).abs() <= LARGEST_ROUNDING_DIFFERENCE
}

proptest! {
    #[test]
    fn blood_and_rust_give_the_same_features_up_to_rounding(
        audio in proptest::collection::vec(-1.0_f32..=1.0, 0..4_800),
    ) {
        let blood = avatar_blood::log_mel_features(&audio);
        let rust = avatar_listening::mel::log_mel_features(&audio);
        prop_assert_eq!(frames_of(blood.as_ref()), frames_of(rust.as_ref()));
        let (blood, rust) = (values_of(blood), values_of(rust));
        prop_assert_eq!(blood.len(), rust.len());
        prop_assert!(blood.iter().zip(&rust).all(|(blood, rust)| agree(*blood, *rust)));
    }
}

#[test]
fn threads_share_the_blood_library() {
    let audio: Vec<f32> = (0_u8..=255).cycle().take(8_000).map(f32::from).collect();
    let expected = avatar_blood::log_mel_features(&audio);
    let compare = || assert_eq!(avatar_blood::log_mel_features(&audio), expected);
    std::thread::scope(|scope| {
        let running = [(); 4].map(|()| scope.spawn(compare));
        assert_eq!(running.len(), 4);
    });
}
