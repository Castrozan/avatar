use super::arithmetic::cosine_similarity;

struct Cluster {
    member_sum: Vec<f64>,
}

impl Cluster {
    fn absorb(&mut self, embedding: &[f64]) {
        let totals = self.member_sum.iter_mut().zip(embedding);
        totals.for_each(|(total, value)| *total += value);
    }
}

pub struct VoiceLabels {
    threshold: f64,
    clusters: Vec<Cluster>,
}

fn nearest(clusters: &[Cluster], embedding: &[f64]) -> Option<(usize, f64)> {
    let similarity = |(index, cluster): (usize, &Cluster)| {
        (index, cosine_similarity(embedding, &cluster.member_sum))
    };
    clusters
        .iter()
        .enumerate()
        .map(similarity)
        .reduce(|best, next| if next.1 > best.1 { next } else { best })
}

impl VoiceLabels {
    #[must_use]
    pub fn new(threshold: f64) -> Self {
        Self {
            threshold,
            clusters: Vec::new(),
        }
    }

    fn joined_cluster(&self, embedding: &[f64]) -> Option<usize> {
        let (index, score) = nearest(&self.clusters, embedding)?;
        (score >= self.threshold).then_some(index)
    }

    fn found_cluster(&mut self, width: usize) -> usize {
        self.clusters.push(Cluster {
            member_sum: vec![0.0; width],
        });
        self.clusters.len() - 1
    }

    fn admit(&mut self, embedding: &[f64]) -> usize {
        let joined = self.joined_cluster(embedding);
        let index = joined.unwrap_or_else(|| self.found_cluster(embedding.len()));
        self.clusters[index].absorb(embedding);
        index
    }

    pub fn label(&mut self, embedding: &[f64]) -> Option<String> {
        let usable = !embedding.is_empty();
        usable.then(|| format!("Speaker {}", self.admit(embedding) + 1))
    }
}
