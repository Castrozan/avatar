use std::collections::HashMap;
use std::path::Path;

use avatar_listening::listener::onnx::ModelLoadError;
use tract_onnx::onnx;
use tract_onnx::pb::{GraphProto, ModelProto, NodeProto, TensorProto};
use tract_onnx::prelude::{Framework, TractResult};

const SPECTRUM_BASIS: &str = "stft.forward_basis_buffer";
const SIXTEEN_KILOHERTZ_BASIS: [i64; 3] = [258, 1, 256];
const INLINED_NAME_MARK: &str = "__Inline_0__";

pub(super) struct Tensors(HashMap<String, TensorProto>);

pub(super) fn sixteen_kilohertz(path: &Path) -> TractResult<Tensors> {
    let model = onnx().proto_model_for_path(path)?;
    let tensors = branches(&model).map(constants).find(|constants| {
        constants
            .get(SPECTRUM_BASIS)
            .is_some_and(|basis| basis.dims == SIXTEEN_KILOHERTZ_BASIS)
    });
    Ok(Tensors(tensors.unwrap_or_default()))
}

fn branches(model: &ModelProto) -> impl Iterator<Item = &GraphProto> {
    let nodes = model.graph.iter().flat_map(|graph| &graph.node);
    nodes
        .flat_map(|node| &node.attribute)
        .filter_map(|attribute| attribute.g.as_ref())
}

fn constants(graph: &GraphProto) -> HashMap<String, TensorProto> {
    graph.node.iter().filter_map(constant).collect()
}

fn constant(node: &NodeProto) -> Option<(String, TensorProto)> {
    let tensor = node.attribute.first()?.t.clone()?;
    let (_, name) = node.output.first()?.split_once(INLINED_NAME_MARK)?;
    Some((name.to_owned(), tensor))
}

impl Tensors {
    pub(super) fn values<const RANK: usize>(
        &self,
        name: &str,
        shape: [usize; RANK],
    ) -> Result<Vec<f32>, ModelLoadError> {
        let failure =
            || ModelLoadError(format!("the voice model has no {name} of shape {shape:?}"));
        let tensor = self.0.get(name).ok_or_else(failure)?;
        let values: Vec<f32> = tensor
            .raw_data
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .collect();
        let shaped = tensor.dims.iter().map(|size| usize::try_from(*size).ok());
        let expected = shape.iter().map(|size| Some(*size));
        let complete = values.len() == shape.iter().product::<usize>();
        if !shaped.eq(expected) || !complete || !values.iter().all(|value| value.is_finite()) {
            return Err(failure());
        }
        Ok(values)
    }
}
