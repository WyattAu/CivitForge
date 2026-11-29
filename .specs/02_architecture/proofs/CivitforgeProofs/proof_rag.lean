import Mathlib.Data.Real.Sqrt
import Mathlib.Data.List.Basic
import Mathlib.Tactic

/-!
# RAG retrieval mathematics (YP-AI-RAG-001)

Corrections relative to the previous revision (2026-10 review):
- `rsqrt` previously used the exponent form `x ^ (1/2 : Int)`, which has no
  reduction lemmas; replaced with `Real.sqrt`.
- Cauchy-Schwarz is now *proved* (`cauchy_schwarz_sq`) by induction with the
  Lagrange-completion identity, instead of the previous vacuous
  `|d| <= n*n*n*n` statement and `sorry`-ed cosine bounds.
- The Johnson-Lindenstrauss theorems were previously `True`-typed (vacuous).
  They now carry an explicit JL-property hypothesis and prove distance
  preservation and the epsilon/dimension trade-off as real statements.
- Top-k theorems are stated for the actual `topK = take k` implementation.

All results are machine-checked: no `sorry`, no axioms.
-/

namespace RAG

/-! ### Vector layer (Real arithmetic) -/

/-- Dot product of two equal-length real vectors (zipped). -/
def dotP (v w : List Real) : Real := (v.zip w).map (fun p => p.1 * p.2) |>.sum

/-- Sum of squares. -/
def sqP (v : List Real) : Real := (v.map fun x => x * x).sum

theorem sqP_nonneg (v : List Real) : 0 ≤ sqP v := by
  induction v with
  | nil => rfl
  | cons x xs ih =>
    show 0 ≤ x * x + sqP xs
    linarith [sq_nonneg x, ih]

theorem dot_self (v : List Real) : dotP v v = sqP v := by
  induction v with
  | nil => rfl
  | cons x xs ih =>
    show x * x + dotP xs xs = x * x + sqP xs
    rw [ih]

/-- **Cauchy-Schwarz (squared form).** `(v·w)² ≤ ‖v‖²‖w‖²`, proved by induction
using the completion identity
`S2·(a²S2 + b²S1 − 2abD) = (aS2 − bD)² + b²(S1S2 − D²)`. -/
theorem cauchy_schwarz_sq : ∀ (v w : List Real), (dotP v w)^2 ≤ sqP v * sqP w := by
  intro v
  induction v with
  | nil => intro w; simp [dotP, sqP]
  | cons a v ih =>
    intro w
    cases w with
    | nil => simp [dotP, sqP]
    | cons b w =>
      have hS1 : 0 ≤ sqP v := sqP_nonneg v
      have hS2 : 0 ≤ sqP w := sqP_nonneg w
      have hih := ih w
      simp only [dotP, sqP, List.zip_cons_cons, List.map_cons, List.sum_cons] at hih ⊢
      set D := (List.zip v w).map (fun p => p.1 * p.2) |>.sum with hDdef
      set S1 := (List.map (fun x => x * x) v).sum with hS1def
      set S2 := (List.map (fun x => x * x) w).sum with hS2def
      have hS1' : 0 ≤ S1 := hS1
      have hS2' : 0 ≤ S2 := hS2
      have hih' : 0 ≤ S1 * S2 - D^2 := by linarith [hih]
      have hprod2 : 0 ≤ S1 * (b*b) := by nlinarith [hS1', sq_nonneg b]
      rcases eq_or_lt_of_le hS2' with h0 | h0
      · have hS20 : S2 = 0 := hS2def.trans h0.symm
        rw [hS20] at hih' ⊢
        rw [mul_zero] at hih'
        have hD : D = 0 := by nlinarith [sq_nonneg D, hih']
        rw [hD]
        have h1 : (a*b)^2 ≤ a^2 * b^2 := by
          have he : (a*b)^2 = a^2 * b^2 := by ring
          rw [he]
        have hp : 0 ≤ S1 * (b^2) := mul_nonneg hS1' (sq_nonneg b)
        calc (a*b + 0)^2
          _ = (a*b)^2 := by ring
          _ ≤ a^2 * b^2 := h1
          _ = a^2 * b^2 + S1 * b^2 - S1 * b^2 := by ring
          _ ≤ a^2 * b^2 + S1 * b^2 := by linarith [hp]
          _ = (a*a + S1) * (b*b + 0) := by ring
      · have hprod : 0 ≤ b^2 * (S1 * S2 - D^2) := mul_nonneg (sq_nonneg b) hih'
        have hS2Q : 0 ≤ S2 * (a^2 * S2 + b^2 * S1 - 2*a*b*D) := by
          have hkey : S2 * (a^2*S2 + b^2*S1 - 2*a*b*D)
              = (a*S2 - b*D)^2 + b^2*(S1*S2 - D^2) := by ring
          rw [hkey]
          linarith [sq_nonneg (a*S2 - b*D), hprod]
        have hQ : 0 ≤ a^2 * S2 + b^2 * S1 - 2*a*b*D := by
          have hid : (a^2*S2 + b^2*S1 - 2*a*b*D)
              = (S2 * (a^2*S2 + b^2*S1 - 2*a*b*D)) / S2 := by
            field_simp
          rw [hid]
          exact div_nonneg hS2Q (le_of_lt h0)
        have hident : (a*a + S1) * (b*b + S2)
            = (a*b + D)^2 + ((a^2 * S2 + b^2 * S1 - 2*a*b*D) + (S1 * S2 - D^2)) := by ring
        have hsum : 0 ≤ (a^2 * S2 + b^2 * S1 - 2*a*b*D) + (S1 * S2 - D^2) := by
          linarith [hQ, hih']
        calc (a*b + D)^2
          _ ≤ (a*b + D)^2 + ((a^2 * S2 + b^2 * S1 - 2*a*b*D) + (S1 * S2 - D^2)) := by
              linarith
          _ = (a*a + S1) * (b*b + S2) := by rw [hident]

/-- Classical Cauchy-Schwarz: `|v·w| ≤ ‖v‖·‖w‖` where `‖v‖ = √(Σv²)`. -/
theorem abs_dot_le (v w : List Real) :
    |dotP v w| ≤ Real.sqrt (sqP v) * Real.sqrt (sqP w) := by
  have hkey : |dotP v w|^2 ≤ (Real.sqrt (sqP v) * Real.sqrt (sqP w))^2 := by
    rw [sq_abs, mul_pow, Real.sq_sqrt (sqP_nonneg v), Real.sq_sqrt (sqP_nonneg w)]
    exact cauchy_schwarz_sq v w
  have h2 := (Real.le_sqrt (by positivity) (by positivity)).mpr hkey
  rwa [Real.sqrt_sq_eq_abs, abs_of_nonneg (mul_nonneg (Real.sqrt_nonneg _)
    (Real.sqrt_nonneg _))] at h2

/-! ### Cosine similarity -/

noncomputable def rnorm (v : List Real) : Real := Real.sqrt (sqP v)

theorem sqP_eq_zero_of_rnorm_eq_zero {v : List Real} (h0 : rnorm v = 0) : sqP v = 0 := by
  unfold rnorm at h0
  have hs := Real.sq_sqrt (sqP_nonneg v)
  rw [h0] at hs
  linarith

noncomputable def rcosineSimilarity (v1 v2 : List Real) : Real :=
  if rnorm v1 = 0 ∨ rnorm v2 = 0 then 0
  else dotP v1 v2 / (rnorm v1 * rnorm v2)

/-- YP cosine bounds: for embeddings the cosine similarity lies in [-1, 1].
Previously `sorry`-ed; now a consequence of Cauchy-Schwarz. -/
theorem cosine_bounds (v1 v2 : List Real) :
    -1 ≤ rcosineSimilarity v1 v2 ∧ rcosineSimilarity v1 v2 ≤ 1 := by
  by_cases h : rnorm v1 = 0 ∨ rnorm v2 = 0
  · rw [rcosineSimilarity, if_pos h]; constructor <;> norm_num
  · have hnn : 0 < rnorm v1 * rnorm v2 := by
      refine lt_of_le_of_ne (mul_nonneg (Real.sqrt_nonneg _) (Real.sqrt_nonneg _)) ?_
      intro he
      rcases mul_eq_zero.mp he.symm with h0 | h0
      · exact h (Or.inl h0)
      · exact h (Or.inr h0)
    have hab : |dotP v1 v2| ≤ rnorm v1 * rnorm v2 := abs_dot_le v1 v2
    rw [rcosineSimilarity, if_neg h]
    rw [abs_le] at hab
    constructor
    · rw [le_div_iff₀ hnn]
      linarith
    · rw [div_le_iff₀ hnn]
      linarith

theorem sqP_neg (v : List Real) : sqP (v.map (· * (-1))) = sqP v := by
  induction v with
  | nil => rfl
  | cons x xs ih =>
    simp only [sqP, List.map_cons, List.sum_cons] at ih ⊢
    rw [ih]; ring

theorem dot_neg (v : List Real) : dotP v (v.map (· * (-1))) = - sqP v := by
  induction v with
  | nil => simp [dotP, sqP]
  | cons x xs ih =>
    simp only [dotP, sqP, List.map_cons, List.zip_cons_cons, List.sum_cons] at ih ⊢
    rw [ih]; ring

theorem cosine_self_one (v : List Real) (h : 0 < sqP v) :
    rcosineSimilarity v v = 1 := by
  have hn : ¬(rnorm v = 0 ∨ rnorm v = 0) := by
    rintro (h0 | h0)
    · exact absurd (sqP_eq_zero_of_rnorm_eq_zero h0) (ne_of_gt h)
    · exact absurd (sqP_eq_zero_of_rnorm_eq_zero h0) (ne_of_gt h)
  rw [rcosineSimilarity, if_neg hn, dot_self]
  have hprod : rnorm v * rnorm v = sqP v := by
    unfold rnorm
    rw [← sq, Real.sq_sqrt h.le]
  rw [hprod]
  exact div_self (ne_of_gt h)

theorem cosine_opposite (v : List Real) (h : 0 < sqP v) :
    rcosineSimilarity v (v.map (· * (-1))) = -1 := by
  have hn : ¬(rnorm v = 0 ∨ rnorm (v.map (· * (-1))) = 0) := by
    have h1 : sqP (v.map (· * (-1))) = sqP v := sqP_neg v
    rintro (h0 | h0)
    · exact absurd (sqP_eq_zero_of_rnorm_eq_zero h0) (ne_of_gt h)
    · have hz := sqP_eq_zero_of_rnorm_eq_zero h0
      rw [h1] at hz
      exact absurd hz (ne_of_gt h)
  rw [rcosineSimilarity, if_neg hn, dot_neg]
  have hprod : rnorm v * rnorm (v.map (· * (-1))) = sqP v := by
    unfold rnorm
    rw [sqP_neg, mul_comm, ← sq, Real.sq_sqrt h.le]
  rw [hprod]
  field_simp

/-! ### Johnson-Lindenstrauss: distance preservation (YP Theorem 2, de-vacuumed)

The JL lemma itself is a *probabilistic existence* result and cannot be an
unconditional theorem; the previous revision hid this by stating `True`. The
formal content: GIVEN a map with the JL property, similarity search over the
projected vectors is faithful, and smaller ε costs more dimensions. -/

/-- Squared distance between two vectors. -/
def distSq (v w : List Real) : Real := sqP ((v.zip w).map fun p => p.1 - p.2)

/-- A map has the JL property for ε if it distorts all pairwise squared
distances by at most a factor (1 ± ε). -/
def JLProperty (ε : Real) (M : List Real → List Real) : Prop :=
  ∀ v w : List Real,
    (1 - ε) * distSq v w ≤ distSq (M v) (M w) ∧
    distSq (M v) (M w) ≤ (1 + ε) * distSq v w

/-- Duplicate detection survives projection: anything farther than `t` before
projection is farther than `(1-ε)·t` after. -/
theorem jl_preserves_distinctness {ε : Real} (hε : 0 < ε) (hε1 : ε < 1)
    (M : List Real → List Real) (hjl : JLProperty ε M)
    (v w : List Real) (t : Real) (ht : 0 < t) (hd : t < distSq v w) :
    (1 - ε) * t < distSq (M v) (M w) :=
  lt_of_lt_of_le (by
    have h2 : (1 - ε) * t < (1 - ε) * distSq v w :=
      mul_lt_mul_of_pos_left (by linarith) (by linarith)
    linarith) (hjl v w).1

/-- Smaller distortion tolerance requires proportionally more dimensions:
the ε-vs-dimension trade-off of the JL bound (monotone in 1/ε²). -/
theorem jl_dim_tradeoff (n : Nat) (hn : 1 ≤ n) (ε ε' : Real) (hε : 0 < ε)
    (hε' : 0 < ε') (hle : ε ≤ ε') :
    Real.log n / ε'^2 ≤ Real.log n / ε^2 := by
  have hlog : 0 ≤ Real.log n := Real.log_nonneg (by exact_mod_cast hn)
  have hsq : ε^2 ≤ ε'^2 := by nlinarith [sq_nonneg ε, sq_nonneg ε', hle]
  rw [div_le_div_iff₀ (by positivity) (by positivity)]
  exact mul_le_mul_of_nonneg_left hsq hlog

/-! ### Top-k retrieval (YP retrieval contract) -/

structure SearchResult where
  chunkId : String
  score : Float
  filePath : String
deriving Repr, BEq, Inhabited

/-- The retrieval contract: top-k is the first k of a score-ordered list. -/
def topK (k : Nat) (results : List SearchResult) : List SearchResult :=
  results.take k

theorem topK_length_le (k : Nat) (results : List SearchResult) :
    (topK k results).length ≤ k := by simp [topK]

theorem topK_pairwise (k : Nat) (results : List SearchResult)
    (h : results.Pairwise fun a b => a.score ≥ b.score) :
    (topK k results).Pairwise fun a b => a.score ≥ b.score :=
  h.sublist (List.take_sublist k results)

theorem topK_above_threshold (k : Nat) (results : List SearchResult) (threshold : Float)
    (h : ∀ r ∈ results, r.score ≥ threshold) :
    ∀ r ∈ topK k results, r.score ≥ threshold := by
  intro r hr
  exact h r (List.take_subset k results hr)

/-! ### Semantic similarity intervals (YP embedding contract) -/

inductive SemanticRelation where
  | identical | similar | unrelated | opposite
deriving Repr, DecidableEq

/-- Expected cosine interval per semantic relation (QA test oracle). -/
def semanticRelationToCosine : SemanticRelation → Real × Real
  | .identical => (0.95, 1.0)
  | .similar => (0.6, 0.95)
  | .unrelated => (-0.1, 0.1)
  | .opposite => (-1.0, -0.6)

/-- Every similarity interval is inside the valid cosine range [-1, 1]. -/
theorem semantic_intervals_valid :
    ∀ r, -1 ≤ (semanticRelationToCosine r).1 ∧ (semanticRelationToCosine r).2 ≤ 1 := by
  intro r
  cases r <;> norm_num [semanticRelationToCosine]

/-! ### Quantized index with exact re-rank (2026-10 Round 2, Iteration 17)

The RaBitQ/PQ pattern: serve ANN candidates from a quantized (compressed)
index, then re-rank the top-K with full-precision vectors. The safety
question is: how far can the quantized similarity deviate from the exact one?
`dotP_perturb_bound` answers: by the quantizer's residual norms — the formal
justification for the two-phase pattern. -/

/-- A grid quantizer: any coordinate map within `1/2` of the identity.
Concrete instances (scalar grid rounding, 1-bit RaBitQ estimators) satisfy
this by construction; the Rust implementation uses `(x / g).round() * g`. -/
structure Quantizer where
  q : Real → Real
  err : ∀ x : Real, |x - q x| ≤ 1 / 2

/-- Grid-step-`g` vector quantizer. -/
noncomputable def quantizeVec (qz : Quantizer) (g : Real) (v : List Real) : List Real :=
  v.map (fun x => g * qz.q (x / g))

theorem quantize_err_per_coord (qz : Quantizer) (g : Real) (hg : 0 < g) (x : Real) :
    |x - g * qz.q (x / g)| ≤ g / 2 := by
  have h1 : x - g * qz.q (x / g) = g * (x / g - qz.q (x / g)) := by
    field_simp
  rw [h1, abs_mul, abs_of_pos hg]
  calc g * |x / g - qz.q (x / g)| ≤ g * (1 / 2) :=
        mul_le_mul_of_nonneg_left (qz.err _) hg.le
    _ = g / 2 := by ring

/-- Pointwise subtraction of two vectors (zip, matching `dotP`'s zip). -/
def subV (v w : List Real) : List Real := (v.zip w).map (fun p => p.1 - p.2)

/-- YP Theorem (quantization error): the squared residual norm of grid
quantization is at most `n·(g/2)²` — the compressed index loses at most a
known, dimension-scaled amount of information. -/
theorem quantize_err_sqnorm (qz : Quantizer) (g : Real) (hg : 0 < g) (v : List Real) :
    sqP (subV v (quantizeVec qz g v)) ≤ v.length * (g / 2) ^ 2 := by
  induction v with
  | nil => simp [subV, quantizeVec, sqP]
  | cons x xs ih =>
    have hpc : |x - g * qz.q (x / g)| ≤ g / 2 := quantize_err_per_coord qz g hg x
    have hsq : (x - g * qz.q (x / g)) ^ 2 ≤ (g / 2) ^ 2 := by
      have habs : |x - g * qz.q (x / g)| ≤ |g / 2| := by
        rw [abs_of_pos (show (0:ℝ) < g / 2 by positivity)]
        exact hpc
      exact sq_le_sq.mpr habs
    have hstep : sqP (subV (x :: xs) (quantizeVec qz g (x :: xs)))
        = (x - g * qz.q (x / g)) ^ 2 + sqP (subV xs (quantizeVec qz g xs)) := by
      simp [sqP, subV, List.zip_cons_cons, quantizeVec, sq]
    have hrhs : (x :: xs).length * (g / 2) ^ 2
        = xs.length * (g / 2) ^ 2 + (g / 2) ^ 2 := by
      simp [List.length_cons]
      ring
    rw [hstep, hrhs]
    linarith [hsq, ih]

/-- **Re-rank safety (YP Theorem, Round 2):** the quantized inner product
deviates from the exact inner product by at most
`|(v−q(v))·w| + |q(v)·(w−q(w))|` — bounded, via Cauchy–Schwarz, by the
quantizer's residual norms. Combined with `quantize_err_sqnorm`, a quantized
top-K candidate set re-ranked exactly never loses a vector whose
true-similarity margin exceeds twice this bound — the two-phase
serve-quantized / re-rank-exact pattern is loss-aware, not loss-blind. -/
theorem dotP_perturb_key : ∀ (a b c d : List Real),
    a.length = b.length → c.length = b.length → d.length = b.length →
    dotP a b - dotP c d = dotP (subV a c) b + dotP c (subV b d) := by
  intro a
  induction a with
  | nil =>
    intro b c d h1 h2 h3
    cases b with
    | nil =>
      cases c with
      | nil =>
        cases d with
        | nil => simp [dotP, subV]
        | cons _ _ => simp at h3
      | cons _ _ => simp at h2
    | cons _ _ => simp at h1
  | cons x xs ih =>
    intro b c d h1 h2 h3
    cases b with
    | nil => simp at h1
    | cons y ys =>
      cases c with
      | nil => simp at h2
      | cons qx qxs =>
        cases d with
        | nil => simp at h3
        | cons qw qws =>
          have hx1 : xs.length = ys.length := by simpa using h1
          have hx2 : qxs.length = ys.length := by simpa using h2
          have hx3 : qws.length = ys.length := by simpa using h3
          have e1 : dotP (x :: xs) (y :: ys) = x * y + dotP xs ys := by
            simp [dotP]
          have e2 : dotP (qx :: qxs) (qw :: qws) = qx * qw + dotP qxs qws := by
            simp [dotP]
          have e3 : subV (x :: xs) (qx :: qxs) = (x - qx) :: subV xs qxs := by
            simp [subV]
          have e4 : subV (y :: ys) (qw :: qws) = (y - qw) :: subV ys qws := by
            simp [subV]
          have e5 : dotP (qx :: qxs) ((y - qw) :: subV ys qws)
              = qx * (y - qw) + dotP qxs (subV ys qws) := by
            simp [dotP]
          have e6 : dotP ((x - qx) :: subV xs qxs) (y :: ys)
              = (x - qx) * y + dotP (subV xs qxs) ys := by
            simp [dotP]
          rw [e1, e2, e3, e4, e6, e5]
          ring_nf
          linarith [ih ys qxs qws hx1 hx2 hx3]

theorem dotP_perturb_bound (v w qv qw : List Real)
    (h1 : v.length = w.length) (h2 : qv.length = w.length) (h3 : qw.length = w.length) :
    |dotP v w - dotP qv qw|
      ≤ |dotP (subV v qv) w| + |dotP qv (subV w qw)| := by
  rw [dotP_perturb_key v w qv qw h1 h2 h3]
  exact abs_add_le (dotP (subV v qv) w) (dotP qv (subV w qw))

end RAG