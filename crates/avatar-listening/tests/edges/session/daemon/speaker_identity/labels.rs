use avatar_listening::listener::speaker_identity::VoiceLabels;
use proptest::prelude::*;

const THRESHOLD: f64 = 0.55;
const DIRECTIONS: usize = 6;

fn direction_with_noise(direction: usize, noise: &[f64]) -> Vec<f64> {
    (0..DIRECTIONS)
        .map(|axis| noise[axis] + f64::from(u8::from(axis == direction)))
        .collect()
}

fn noise() -> impl Strategy<Value = Vec<f64>> {
    prop::collection::vec(-0.1_f64..0.1, DIRECTIONS)
}

fn heard_sequence() -> impl Strategy<Value = Vec<(usize, Vec<f64>)>> {
    prop::collection::vec((0..DIRECTIONS, noise()), 1..40)
}

fn arbitrary_embeddings() -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec(prop::collection::vec(-1.0_f64..1.0, 1..8), 0..30)
}

fn label_all(labels: &mut VoiceLabels, embeddings: &[Vec<f64>]) -> Vec<Option<String>> {
    embeddings
        .iter()
        .map(|embedding| labels.label(embedding))
        .collect()
}

fn speaker(number: usize) -> String {
    format!("Speaker {number}")
}

proptest! {
    #[test]
    fn embeddings_pointing_the_same_way_share_a_label(
        base in prop::collection::vec(0.1_f64..1.0, 1..12),
        scale in 0.01_f64..100.0,
    ) {
        let mut labels = VoiceLabels::new(THRESHOLD);
        let scaled: Vec<f64> = base.iter().map(|value| value * scale).collect();
        prop_assert_eq!(labels.label(&base), Some(speaker(1)));
        prop_assert_eq!(labels.label(&scaled), Some(speaker(1)));
    }

    #[test]
    fn each_voice_keeps_the_label_it_first_received(heard in heard_sequence()) {
        let mut labels = VoiceLabels::new(THRESHOLD);
        let mut first_seen: Vec<usize> = Vec::new();
        for (direction, noise) in heard {
            let embedding = direction_with_noise(direction, &noise);
            if !first_seen.contains(&direction) {
                first_seen.push(direction);
            }
            let position = first_seen.iter().position(|seen| *seen == direction);
            prop_assert_eq!(labels.label(&embedding), Some(speaker(position.unwrap_or_default() + 1)));
        }
    }

    #[test]
    fn an_embedding_below_the_threshold_from_every_centroid_gets_a_new_label(
        embeddings in arbitrary_embeddings(),
    ) {
        let mut labels = VoiceLabels::new(2.0);
        let expected: Vec<_> = (1..=embeddings.len()).map(|number| Some(speaker(number))).collect();
        prop_assert_eq!(label_all(&mut labels, &embeddings), expected);
    }

    #[test]
    fn an_embedding_at_or_above_the_threshold_joins_the_first_voice(
        embeddings in prop::collection::vec(prop::collection::vec(-1.0_f64..1.0, 4), 1..30),
    ) {
        let mut labels = VoiceLabels::new(-1.0);
        prop_assert!(label_all(&mut labels, &embeddings).iter().all(|label| *label == Some(speaker(1))));
    }

    #[test]
    fn an_empty_embedding_gets_no_label_and_takes_no_number(
        embedding in prop::collection::vec(0.1_f64..1.0, 1..8),
    ) {
        let mut labels = VoiceLabels::new(THRESHOLD);
        prop_assert_eq!(labels.label(&[]), None);
        prop_assert_eq!(labels.label(&embedding), Some(speaker(1)));
    }

    #[test]
    fn the_same_embeddings_in_the_same_order_get_the_same_labels(
        embeddings in arbitrary_embeddings(),
    ) {
        let first = label_all(&mut VoiceLabels::new(THRESHOLD), &embeddings);
        let second = label_all(&mut VoiceLabels::new(THRESHOLD), &embeddings);
        prop_assert_eq!(first, second);
    }
}
