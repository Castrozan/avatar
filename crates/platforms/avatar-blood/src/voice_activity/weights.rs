use avatar_listening::listener::onnx::ModelLoadError;

use super::fourier_tables::{self, FREQUENCIES};
use super::tensors::Tensors;

const BLOCK: usize = 64;
const HIDDEN: usize = 128;
const GATES: usize = HIDDEN * 4;
const KERNEL: usize = 3;
const PACKED_VALUES: usize = 272_897;
const CACHE_LINE_BYTES: usize = 64;
const CACHE_LINE_VALUES: usize = CACHE_LINE_BYTES / size_of::<f32>();
const WINOGRAD: [[f64; KERNEL]; 6] = [
    [1.0 / 4.0, 0.0, 0.0],
    [-1.0 / 6.0, -1.0 / 6.0, -1.0 / 6.0],
    [-1.0 / 6.0, 1.0 / 6.0, -1.0 / 6.0],
    [1.0 / 24.0, 1.0 / 12.0, 1.0 / 6.0],
    [1.0 / 24.0, -1.0 / 12.0, 1.0 / 6.0],
    [0.0, 0.0, 1.0],
];

pub(super) struct Weights {
    padded: Vec<f32>,
    start: usize,
}

impl Weights {
    pub(super) fn pack(tensors: &Tensors) -> Result<Self, ModelLoadError> {
        let mut packed = Vec::with_capacity(PACKED_VALUES);
        fourier_tables::append(tensors, &mut packed)?;
        append_first_layer(tensors, &mut packed)?;
        append_layer(tensors, &mut packed, 1, [64, 128], &[0, 1, 2])?;
        append_layer(tensors, &mut packed, 2, [64, 64], &[1, 2])?;
        append_layer(tensors, &mut packed, 3, [128, 64], &[1])?;
        append_recurrent_layer(tensors, &mut packed)?;
        packed.extend(tensors.values("decoder.decoder.2.weight", [1, HIDDEN, 1])?);
        packed.extend(tensors.values("decoder.decoder.2.bias", [1])?);
        Ok(Self::on_a_cache_line(&packed))
    }

    pub(super) fn as_slice(&self) -> &[f32] {
        &self.padded[self.start..self.start + PACKED_VALUES]
    }

    fn on_a_cache_line(packed: &[f32]) -> Self {
        let mut padded = vec![0.0; packed.len() + CACHE_LINE_VALUES];
        let start = padded.as_ptr().align_offset(CACHE_LINE_BYTES);
        padded[start..start + packed.len()].copy_from_slice(packed);
        Self { padded, start }
    }
}

fn append_blocks(
    packed: &mut Vec<f32>,
    rows: usize,
    outputs: usize,
    value: impl Fn(usize, usize) -> f32,
) {
    for block in (0..outputs).step_by(BLOCK) {
        for row in 0..rows {
            packed.extend((block..block + BLOCK).map(|output| value(row, output)));
        }
    }
}

fn append_first_layer(tensors: &Tensors, packed: &mut Vec<f32>) -> Result<(), ModelLoadError> {
    let shape = [HIDDEN, FREQUENCIES, KERNEL];
    let weights = tensors.values("encoder.0.reparam_conv.weight", shape)?;
    for product in WINOGRAD {
        append_blocks(packed, FREQUENCIES, HIDDEN, |input, output| {
            let taps = &weights[(output * FREQUENCIES + input) * KERNEL..][..KERNEL];
            let terms = product.iter().zip(taps);
            terms
                .map(|(scale, tap)| scale * f64::from(*tap))
                .sum::<f64>() as f32
        });
    }
    packed.extend(tensors.values("encoder.0.reparam_conv.bias", [HIDDEN])?);
    Ok(())
}

fn append_layer(
    tensors: &Tensors,
    packed: &mut Vec<f32>,
    index: usize,
    [outputs, inputs]: [usize; 2],
    taps: &[usize],
) -> Result<(), ModelLoadError> {
    let name = format!("encoder.{index}.reparam_conv");
    let weights = tensors.values(&format!("{name}.weight"), [outputs, inputs, KERNEL])?;
    append_blocks(packed, taps.len() * inputs, outputs, |row, output| {
        weights[(output * inputs + row % inputs) * KERNEL + taps[row / inputs]]
    });
    packed.extend(tensors.values(&format!("{name}.bias"), [outputs])?);
    Ok(())
}

fn append_recurrent_layer(tensors: &Tensors, packed: &mut Vec<f32>) -> Result<(), ModelLoadError> {
    let sources = [
        tensors.values("decoder.rnn.weight_ih", [GATES, HIDDEN])?,
        tensors.values("decoder.rnn.weight_hh", [GATES, HIDDEN])?,
    ];
    append_blocks(packed, HIDDEN * 2, GATES, |row, output| {
        sources[row / HIDDEN][output * HIDDEN + row % HIDDEN]
    });
    let input_bias = tensors.values("decoder.rnn.bias_ih", [GATES])?;
    let hidden_bias = tensors.values("decoder.rnn.bias_hh", [GATES])?;
    packed.extend(input_bias.iter().zip(hidden_bias).map(|(a, b)| a + b));
    Ok(())
}
