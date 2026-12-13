use avatar_live::session::{Situation, instructions};

use super::TEXTS;
use crate::support::{Outcome, cases, text};

const IN_A_CALL: Situation<'static> = Situation {
    taking_over: false,
    in_a_call: true,
    brief: None,
};

#[test]
fn a_call_adds_its_policy_to_the_fixed_instructions() -> Outcome {
    let expected = &cases(TEXTS, 1)?[0];
    let (fixed, policy) = (
        text(&expected["instructions"]),
        text(&expected["in_a_call"]),
    );
    assert_eq!(instructions(IN_A_CALL), format!("{fixed}{policy}"));
    Ok(())
}

#[test]
fn the_hand_over_notice_follows_the_call_policy() -> Outcome {
    let expected = &cases(TEXTS, 1)?[0];
    let taking_over = Situation {
        taking_over: true,
        ..IN_A_CALL
    };
    let notice = text(&expected["taking_over"]);
    let in_a_call = instructions(IN_A_CALL);
    assert_eq!(instructions(taking_over), format!("{in_a_call}{notice}"));
    Ok(())
}
