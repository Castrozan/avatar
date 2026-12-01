const STABLE_BELOW: f64 = 2.0;
const CHANGED_ABOVE: f64 = 7.0;

#[derive(Clone, Debug, Default)]
pub struct ScreenWatch {
    previous: Option<Vec<u8>>,
    saved: Option<Vec<u8>>,
}

impl ScreenWatch {
    pub fn see(&mut self, thumbnail: Option<&[u8]>) -> bool {
        let capture_now = thumbnail.is_some_and(|frame| self.stable(frame) && self.changed(frame));
        self.previous = thumbnail.map(<[u8]>::to_vec);
        capture_now
    }

    fn stable(&self, frame: &[u8]) -> bool {
        let previous = self.previous.as_deref();
        previous.is_some_and(|earlier| mean_absolute_difference(earlier, frame) < STABLE_BELOW)
    }

    fn changed(&self, frame: &[u8]) -> bool {
        let saved = self.saved.as_deref();
        saved.is_none_or(|kept| mean_absolute_difference(kept, frame) > CHANGED_ABOVE)
    }

    pub fn saved(&mut self, thumbnail: &[u8]) {
        self.saved = Some(thumbnail.to_vec());
    }
}

#[must_use]
pub fn mean_absolute_difference(first: &[u8], second: &[u8]) -> f64 {
    if first.len() != second.len() {
        return f64::INFINITY;
    }
    let total: u64 = first
        .iter()
        .zip(second)
        .map(|(left, right)| u64::from(left.abs_diff(*right)))
        .sum();
    let count = u32::try_from(first.len().max(1)).unwrap_or(u32::MAX);
    f64::from(u32::try_from(total).unwrap_or(u32::MAX)) / f64::from(count)
}
