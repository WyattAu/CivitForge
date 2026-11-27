//! Grid quantization with exact re-rank (YP-AI-RAG-001 Round 2, Iteration 17;
//! REQ-AI-012).
//!
//! Two-phase pattern: ANN retrieval over quantized vectors (cheap, compressed),
//! then exact re-rank of the top-K with full-precision vectors. Safety bound
//! (proved in `CivitforgeProofs/proof_rag.lean`):
//! `‖v − q(v)‖² ≤ n·(g/2)²` (`quantize_err_sqnorm`) and
//! `|v·w − q(v)·q(w)| ≤ |(v−q(v))·w| + |q(v)·(w−q(w))|`
//! (`dotP_perturb_bound`, via Cauchy–Schwarz) — a quantized top-K re-ranked
//! exactly never loses a vector whose true-similarity margin exceeds twice
//! the bound.

#![forbid(unsafe_code)]

/// Grid quantizer with recorded step `g` (the error bound is computable at
/// query time only if `g` travels with the index — REQ-AI-012).
#[derive(Debug, Clone)]
pub struct GridQuantizer {
    pub grid_step: f32,
}

impl GridQuantizer {
    pub fn new(grid_step: f32) -> Self {
        assert!(grid_step > 0.0, "grid step must be positive");
        Self { grid_step }
    }

    /// Coordinate quantization: `(x / g).round() * g`, error ≤ g/2 per
    /// coordinate.
    pub fn quantize_coord(&self, x: f32) -> f32 {
        (x / self.grid_step).round() * self.grid_step
    }

    pub fn quantize(&self, v: &[f32]) -> Vec<f32> {
        v.iter().map(|&x| self.quantize_coord(x)).collect()
    }

    /// Dimension-scaled residual bound: `‖v − q(v)‖ ≤ √n · (g/2)`
    /// (from `quantize_err_sqnorm`: squared residual ≤ n·(g/2)²).
    pub fn residual_norm_bound(&self, dim: usize) -> f32 {
        (dim as f32).sqrt() * (self.grid_step / 2.0)
    }

    /// Score-perturbation bound for a candidate pair
    /// (from `dotP_perturb_bound` + Cauchy–Schwarz):
    /// `‖v−q(v)‖·‖w‖ + ‖q(v)‖·‖w−q(w)‖`.
    pub fn perturbation_bound(&self, v: &[f32], w: &[f32]) -> f32 {
        let qv = self.quantize(v);
        let qw = self.quantize(w);
        let norm = |u: &[f32]| u.iter().map(|x| x * x).sum::<f32>().sqrt();
        let resid_v: f32 = v
            .iter()
            .zip(&qv)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            .sqrt();
        let resid_w: f32 = w
            .iter()
            .zip(&qw)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            .sqrt();
        resid_v * norm(w) + norm(&qv) * resid_w
    }
}

/// Exact cosine re-rank of ANN candidates: full-precision similarity for the
/// top-K, descending. This is the loss-aware step that makes the quantized
/// index safe (REQ-AI-012).
pub fn rerank_exact<'a>(
    query: &[f32],
    candidates: impl IntoIterator<Item = (usize, &'a [f32])>,
    k: usize,
) -> Vec<(usize, f32)> {
    let qnorm: f32 = query.iter().map(|x| x * x).sum::<f32>().sqrt();
    let mut scored: Vec<(usize, f32)> = candidates
        .into_iter()
        .map(|(id, v)| {
            let dot: f32 = query.iter().zip(v).map(|(a, b)| a * b).sum();
            let vnorm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            let cos = if qnorm == 0.0 || vnorm == 0.0 {
                0.0
            } else {
                dot / (qnorm * vnorm)
            };
            (id, cos)
        })
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored.truncate(k);
    scored
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_coordinate_error_within_half_grid() {
        let q = GridQuantizer::new(0.25);
        for x in [-1.7f32, -0.3, 0.0, 0.62, 3.9, 12.34] {
            let e = (x - q.quantize_coord(x)).abs();
            assert!(e <= 0.125 + 1e-6, "coord error {e} exceeds g/2 for x={x}");
        }
    }

    #[test]
    fn residual_norm_within_dimension_bound() {
        let q = GridQuantizer::new(0.5);
        let v: Vec<f32> = (0..128).map(|i| (i as f32 * 0.37).sin() * 10.0).collect();
        let qv = q.quantize(&v);
        let resid: f32 = v
            .iter()
            .zip(&qv)
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            .sqrt();
        let bound = q.residual_norm_bound(v.len());
        assert!(
            resid <= bound + 1e-4,
            "residual {resid} exceeds √n·(g/2) = {bound}"
        );
    }

    #[test]
    fn quantized_dot_within_perturbation_bound() {
        let q = GridQuantizer::new(0.5);
        let v: Vec<f32> = (0..64).map(|i| (i as f32 * 0.11).sin() * 5.0).collect();
        let w: Vec<f32> = (0..64).map(|i| (i as f32 * 0.23).cos() * 5.0).collect();
        let qv = q.quantize(&v);
        let qw = q.quantize(&w);
        let exact: f32 = v.iter().zip(&w).map(|(a, b)| a * b).sum();
        let approx: f32 = qv.iter().zip(&qw).map(|(a, b)| a * b).sum();
        let bound = q.perturbation_bound(&v, &w);
        assert!(
            (exact - approx).abs() <= bound + 1e-3,
            "perturbation {} exceeds bound {}",
            (exact - approx).abs(),
            bound
        );
    }

    #[test]
    fn rerank_returns_exact_ordering_topk() {
        let query = [1.0f32, 0.0];
        let cands = [
            (0u32, [1.0f32, 0.0].as_slice()),
            (1, [0.0, 1.0].as_slice()),
            (2, [0.6, 0.8].as_slice()),
        ];
        let top = rerank_exact(&query, cands.iter().map(|(i, v)| (*i as usize, *v)), 2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].0, 0, "exact match ranks first");
        assert!((top[0].1 - 1.0).abs() < 1e-6);
        assert_eq!(top[1].0, 2, "0.6 cosine ranks above 0.0");
    }
}
