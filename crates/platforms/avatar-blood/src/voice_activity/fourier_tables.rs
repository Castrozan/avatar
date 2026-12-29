use std::f64::consts::TAU;

use avatar_listening::listener::onnx::ModelLoadError;

use super::tensors::Tensors;

pub(super) const WINDOW: usize = 256;
pub(super) const FREQUENCIES: usize = WINDOW / 2 + 1;
const LAYOUT: f32 = 20262.0;
const SAMPLE_RATE: f32 = 16000.0;
const PASSES: [usize; 3] = [WINDOW / 2, WINDOW / 8, WINDOW / 32];
const BASIS_TOLERANCE: f64 = 1e-6;

pub(super) fn append(tensors: &Tensors, packed: &mut Vec<f32>) -> Result<(), ModelLoadError> {
    let basis = tensors.values("stft.forward_basis_buffer", [FREQUENCIES * 2, 1, WINDOW])?;
    let window = &basis[..WINDOW];
    if !is_windowed_transform(&basis, window) {
        return Err(ModelLoadError(
            "the voice model's spectrum is not a windowed Fourier transform".to_owned(),
        ));
    }
    packed.extend_from_slice(window);
    for size in PASSES {
        for index in 0..size / 4 {
            for step in 1..=3 {
                push_turn(packed, index * step, size);
            }
        }
    }
    packed.extend([LAYOUT, SAMPLE_RATE]);
    for index in 0..FREQUENCIES {
        push_turn(packed, index, WINDOW);
    }
    Ok(())
}

fn angle(numerator: usize, denominator: usize) -> f64 {
    TAU * numerator as f64 / denominator as f64
}

fn push_turn(packed: &mut Vec<f32>, numerator: usize, denominator: usize) {
    let angle = angle(numerator, denominator);
    packed.extend([angle.cos() as f32, -angle.sin() as f32]);
}

fn is_windowed_transform(basis: &[f32], window: &[f32]) -> bool {
    let (cosines, sines) = basis.split_at(FREQUENCIES * WINDOW);
    (0..FREQUENCIES * WINDOW).all(|at| {
        let (frequency, sample) = (at / WINDOW, at % WINDOW);
        let angle = angle(frequency * sample, WINDOW);
        let weight = f64::from(window[sample]);
        let close =
            |value: f32, expected: f64| (f64::from(value) - expected).abs() <= BASIS_TOLERANCE;
        close(cosines[at], weight * angle.cos()) && close(sines[at], -weight * angle.sin())
    })
}
