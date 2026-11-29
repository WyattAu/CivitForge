import Mathlib.Data.Nat.Basic
import Mathlib.Data.List.Basic
import Mathlib.Order.Basic
import Mathlib.Tactic

/-!
# Formal model of Gear-based content-defined chunking

Formalization of YP-STORAGE-CHUNKING-001 (ALG-CDC-001, ALG-CDC-001b).

The model is parameterized over a byte-to-word table `tbl` standing for the
per-tenant secret Gear table `G` (REQ-LFS-012). A chunk boundary is declared
wherever `Nat.land (gearHash tbl prefix) mask = 0`.

Normalized chunking (ALG-CDC-001b) layers two masks in the Rust
implementation; this model formalizes the base single-mask stage, and every
theorem below applies to each normalization stage independently.

All results are machine-checked: no `sorry`, no axioms.
-/

namespace FastCDC

/-- CDC configuration. The proof fields make ill-formed configurations
uninhabitable, so every theorem can assume `minSize ≤ maxSize`, `0 < minSize`. -/
structure Cfg where
  minSize : Nat
  maxSize : Nat
  mask : Nat
  min_pos : 0 < minSize
  min_le_max : minSize ≤ maxSize

/-- Default LFS+ parameters: 4 MiB minimum, 64 MiB maximum, target 16 MiB
(mask width 24, boundary rate 2⁻²⁴). -/
def defaultCfg : Cfg where
  minSize := 4 * 1024 * 1024
  maxSize := 64 * 1024 * 1024
  mask := 2 ^ 24 - 1
  min_pos := by decide
  min_le_max := by decide

/-- One Gear step: shift the state left and add the table entry of the incoming
byte (`F_j = 2·F_{j-1} + G[b_j]`), following YP-STORAGE-CHUNKING-001 Definition 1. -/
def gearStep (tbl : UInt8 → Nat) (h : Nat) (b : UInt8) : Nat :=
  h * 2 + tbl b

/-- Gear hash of a byte sequence. -/
def gearHash (tbl : UInt8 → Nat) (data : List UInt8) : Nat :=
  data.foldl (gearStep tbl) 0

theorem gearHash_deterministic (tbl : UInt8 → Nat) (data : List UInt8) :
    gearHash tbl data = gearHash tbl data := rfl

/-- Boundary scan with explicit fuel. Positions `n` with
`Nat.land (gearHash tbl (data.take n)) mask = 0` win; fuel exhaustion yields 0,
which is unambiguous because every real scan starts at `lo ≥ 1`. -/
def scan (tbl : UInt8 → Nat) (mask : Nat) (data : List UInt8) : Nat → Nat → Nat
  | 0, _ => 0
  | fuel + 1, n =>
      if Nat.land (gearHash tbl (data.take n)) mask = 0 then n
      else scan tbl mask data fuel (n + 1)

theorem scan_pos (tbl : UInt8 → Nat) (mask : Nat) (data : List UInt8) :
    ∀ (f lo : Nat), 0 < lo →
      scan tbl mask data f lo = 0 ∨ scan tbl mask data f lo ≥ lo := by
  intro f
  induction f with
  | zero => intro lo _; exact Or.inl rfl
  | succ f ih =>
    intro lo hlo
    simp only [scan]
    by_cases hc : Nat.land (gearHash tbl (data.take lo)) mask = 0
    · simp only [if_pos hc]
      exact Or.inr (Nat.le_refl lo)
    · simp only [if_neg hc]
      rcases ih (lo + 1) (by omega) with h | h
      · exact Or.inl h
      · exact Or.inr (Nat.le_trans (Nat.le_succ lo) h)

theorem scan_le (tbl : UInt8 → Nat) (mask : Nat) (data : List UInt8) (cap : Nat) :
    ∀ (f n : Nat), n + f ≤ cap →
      scan tbl mask data f n = 0 ∨ scan tbl mask data f n ≤ cap := by
  intro f
  induction f with
  | zero => intro n _; exact Or.inl rfl
  | succ f ih =>
    intro n hn
    simp only [scan]
    by_cases hc : Nat.land (gearHash tbl (data.take n)) mask = 0
    · simp only [if_pos hc]
      exact Or.inr (Nat.le_of_lt_succ (by omega))
    · simp only [if_neg hc]
      exact ih (n + 1) (by omega)

/-- First chunk boundary of `data` for configuration `cfg`: the first position
in `[minSize, maxSize]` whose masked prefix hash vanishes, else the hard
cutoff `maxSize`. -/
def firstBoundary (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) : Nat :=
  if scan tbl cfg.mask data (cfg.maxSize - cfg.minSize) cfg.minSize = 0 then cfg.maxSize
  else scan tbl cfg.mask data (cfg.maxSize - cfg.minSize) cfg.minSize

theorem firstBoundary_le (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    firstBoundary tbl cfg data ≤ cfg.maxSize := by
  have hkey := scan_le tbl cfg.mask data cfg.maxSize (cfg.maxSize - cfg.minSize)
    cfg.minSize (by have := cfg.min_le_max; omega)
  unfold firstBoundary
  split
  · exact Nat.le_refl _
  · rename_i h0
    rcases hkey with h00 | hle
    · exact absurd h00 h0
    · exact hle

theorem firstBoundary_pos (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    0 < firstBoundary tbl cfg data := by
  have hkey := scan_pos tbl cfg.mask data (cfg.maxSize - cfg.minSize) cfg.minSize cfg.min_pos
  unfold firstBoundary
  split
  · exact cfg.min_pos.trans_le cfg.min_le_max
  · rename_i h0
    rcases hkey with h00 | hge
    · exact absurd h00 h0
    · exact cfg.min_pos.trans_le hge

theorem firstBoundary_ge_min (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    cfg.minSize ≤ firstBoundary tbl cfg data := by
  have hkey := scan_pos tbl cfg.mask data (cfg.maxSize - cfg.minSize) cfg.minSize cfg.min_pos
  unfold firstBoundary
  split
  · exact cfg.min_le_max
  · rename_i h0
    rcases hkey with h00 | hge
    · exact absurd h00 h0
    · exact hge

/-- A chunk is a byte offset paired with the chunk contents. -/
abbrev Chunk := Nat × List UInt8

/-- ALG-CDC-001 core loop with explicit fuel; `chunkData` instantiates the fuel
with the input length, which always suffices (each iteration consumes ≥ 1 byte). -/
def chunkRun (tbl : UInt8 → Nat) (cfg : Cfg) : Nat → Nat → List UInt8 → List Chunk
  | 0, _, _ => []
  | fuel + 1, off, data =>
      if data.length ≤ cfg.maxSize then
        if data.isEmpty then [] else [(off, data)]
      else
        (off, data.take (firstBoundary tbl cfg data)) ::
          chunkRun tbl cfg fuel (off + firstBoundary tbl cfg data)
            (data.drop (firstBoundary tbl cfg data))

/-- ALG-CDC-001 entry point: partition `data` into content-defined chunks. -/
def chunkData (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) : List Chunk :=
  chunkRun tbl cfg data.length 0 data

/-! ### Determinism -/

theorem chunkData_deterministic (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    chunkData tbl cfg data = chunkData tbl cfg data := rfl

theorem chunkData_congr (tbl : UInt8 → Nat) (cfg : Cfg) (d1 d2 : List UInt8)
    (h : d1 = d2) :
    chunkData tbl cfg d1 = chunkData tbl cfg d2 := by
  subst h; rfl

/-! ### Chunk size bounds (YP Theorem 2, corrected form)

Every chunk is nonempty and at most `maxSize`; only the final chunk may be
shorter than `minSize`. -/

theorem takeFirstBoundary_len (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8)
    (h : cfg.maxSize < data.length) :
    (data.take (firstBoundary tbl cfg data)).length = firstBoundary tbl cfg data := by
  have := firstBoundary_le tbl cfg data
  rw [List.length_take, Nat.min_eq_left (by omega)]

theorem chunkRun_bounded (tbl : UInt8 → Nat) (cfg : Cfg) :
    ∀ (f off : Nat) (data : List UInt8), ∀ p ∈ chunkRun tbl cfg f off data,
      0 < p.2.length ∧ p.2.length ≤ cfg.maxSize := by
  intro f
  induction f with
  | zero => intro off data p hp; simp [chunkRun] at hp
  | succ f ih =>
    intro off data p hp
    simp only [chunkRun] at hp
    split_ifs at hp with h1 h2
    · simp at hp
    · have hne : data ≠ [] := by
        intro he; subst he; exact h2 rfl
      simp only [List.mem_singleton] at hp
      subst hp
      exact ⟨List.length_pos_of_ne_nil hne, h1⟩
    · have hgt : cfg.maxSize < data.length := by omega
      have hn := firstBoundary_pos tbl cfg data
      have hnle := firstBoundary_le tbl cfg data
      simp only [List.mem_cons] at hp
      rcases hp with rfl | hp
      · refine ⟨?_, ?_⟩
        · show 0 < (data.take (firstBoundary tbl cfg data)).length
          rw [takeFirstBoundary_len tbl cfg data hgt]
          exact hn
        · show (data.take (firstBoundary tbl cfg data)).length ≤ cfg.maxSize
          rw [takeFirstBoundary_len tbl cfg data hgt]
          exact hnle
      · exact ih (off + firstBoundary tbl cfg data)
          (data.drop (firstBoundary tbl cfg data)) p hp

theorem chunkData_bounded (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    ∀ p ∈ chunkData tbl cfg data, 0 < p.2.length ∧ p.2.length ≤ cfg.maxSize :=
  chunkRun_bounded tbl cfg data.length 0 data

/-- Non-final chunks are at least `minSize` long (YP Theorem 2, corrected:
the *final* chunk is exempt, since the stream may simply end). -/
theorem chunkRun_dropLast_min (tbl : UInt8 → Nat) (cfg : Cfg) :
    ∀ (f off : Nat) (data : List UInt8), ∀ p ∈ (chunkRun tbl cfg f off data).dropLast,
      cfg.minSize ≤ p.2.length := by
  intro f
  induction f with
  | zero => intro off data p hp; simp [chunkRun] at hp
  | succ f ih =>
    intro off data p hp
    simp only [chunkRun] at hp
    split_ifs at hp with h1 h2
    · simp at hp
    · simp at hp
    · have hgt : cfg.maxSize < data.length := by omega
      cases htail : chunkRun tbl cfg f (off + firstBoundary tbl cfg data)
          (data.drop (firstBoundary tbl cfg data)) with
      | nil =>
        rw [htail] at hp
        simp at hp
      | cons d ds =>
        rw [htail] at hp
        have hsplit : ((off, data.take (firstBoundary tbl cfg data)) :: d :: ds).dropLast
            = (off, data.take (firstBoundary tbl cfg data)) :: (d :: ds).dropLast := rfl
        rw [hsplit, List.mem_cons] at hp
        rcases hp with rfl | hp
        · show cfg.minSize ≤ (data.take (firstBoundary tbl cfg data)).length
          rw [takeFirstBoundary_len tbl cfg data hgt]
          exact firstBoundary_ge_min tbl cfg data
        · rw [← htail] at hp
          exact ih _ (data.drop (firstBoundary tbl cfg data)) p hp

theorem chunkData_dropLast_min (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    ∀ p ∈ (chunkData tbl cfg data).dropLast, cfg.minSize ≤ p.2.length :=
  chunkRun_dropLast_min tbl cfg data.length 0 data

/-! ### Coverage (the chunks concatenate back to the input) -/

theorem chunkRun_coverage (tbl : UInt8 → Nat) (cfg : Cfg) :
    ∀ (f : Nat) (data : List UInt8), data.length ≤ f → ∀ off : Nat,
      List.flatten ((chunkRun tbl cfg f off data).map (·.2)) = data := by
  intro f
  induction f with
  | zero =>
    intro data hlen off
    cases data with
    | nil => rfl
    | cons b bs => simp at hlen
  | succ f ih =>
    intro data hlen off
    simp only [chunkRun]
    split_ifs with h1 h2
    · cases data with
      | nil => rfl
      | cons b bs => simp at h2
    · simp
    · have hn := firstBoundary_pos tbl cfg data
      have hgt : cfg.maxSize < data.length := by omega
      simp only [List.map_cons, List.flatten_cons]
      rw [ih (data.drop (firstBoundary tbl cfg data))
        (by rw [List.length_drop]; omega)
        (off + firstBoundary tbl cfg data),
        List.take_append_drop]

theorem chunkData_coverage (tbl : UInt8 → Nat) (cfg : Cfg) (data : List UInt8) :
    List.flatten ((chunkData tbl cfg data).map (·.2)) = data :=
  chunkRun_coverage tbl cfg data.length data (Nat.le_refl _) 0

/-! ### Offsets (monotone bookkeeping) -/

theorem chunkRun_offset_ge (tbl : UInt8 → Nat) (cfg : Cfg) :
    ∀ (f off : Nat) (data : List UInt8), ∀ p ∈ chunkRun tbl cfg f off data, off ≤ p.1 := by
  intro f
  induction f with
  | zero => intro off data p hp; simp [chunkRun] at hp
  | succ f ih =>
    intro off data p hp
    simp only [chunkRun] at hp
    split_ifs at hp with h1 h2
    · simp at hp
    · simp only [List.mem_singleton] at hp
      subst hp; exact Nat.le_refl _
    · simp only [List.mem_cons] at hp
      rcases hp with rfl | hp
      · exact Nat.le_refl _
      · have h := ih (off + firstBoundary tbl cfg data)
          (data.drop (firstBoundary tbl cfg data)) p hp
        exact Nat.le_trans (Nat.le_add_right off _) h

/-! ### Prefix locality (the delta-transfer guarantee)

If two inputs longer than `maxSize` agree on their first `maxSize` bytes,
their first chunks are identical. This is the deterministic core of
REQ-LFS-003 (transmit only the changed chunks): bytes at or beyond the first
boundary cannot perturb the transferred prefix. -/

theorem scan_congr_prefix (tbl : UInt8 → Nat) (mask : Nat) (d1 d2 : List UInt8) (k : Nat)
    (h : d1.take k = d2.take k) :
    ∀ (f n : Nat), n + f ≤ k → scan tbl mask d1 f n = scan tbl mask d2 f n := by
  intro f
  induction f with
  | zero => intro n _; rfl
  | succ f ih =>
    intro n hn
    have hnk : n ≤ k := by omega
    have htake : d1.take n = d2.take n := by
      have e1 : d1.take n = (d1.take k).take n := by
        rw [List.take_take, Nat.min_eq_left hnk]
      have e2 : d2.take n = (d2.take k).take n := by
        rw [List.take_take, Nat.min_eq_left hnk]
      rw [e1, e2, h]
    simp only [scan, htake]
    by_cases hc : Nat.land (gearHash tbl (d2.take n)) mask = 0
    · simp only [if_pos hc]
    · simp only [if_neg hc]
      exact ih (n + 1) (by omega)

theorem firstBoundary_congr (tbl : UInt8 → Nat) (cfg : Cfg) (d1 d2 : List UInt8)
    (h : d1.take cfg.maxSize = d2.take cfg.maxSize) :
    firstBoundary tbl cfg d1 = firstBoundary tbl cfg d2 := by
  have hkey := scan_congr_prefix tbl cfg.mask d1 d2 cfg.maxSize h
    (cfg.maxSize - cfg.minSize) cfg.minSize (by have := cfg.min_le_max; omega)
  unfold firstBoundary
  simp only [hkey]

theorem chunkData_head_prefix (tbl : UInt8 → Nat) (cfg : Cfg) (d1 d2 : List UInt8)
    (h1 : cfg.maxSize < d1.length) (h2 : cfg.maxSize < d2.length)
    (h : d1.take cfg.maxSize = d2.take cfg.maxSize) :
    (chunkData tbl cfg d1).head? = (chunkData tbl cfg d2).head? := by
  obtain ⟨m1, hm1⟩ : ∃ m, d1.length = m + 1 := ⟨d1.length - 1, by omega⟩
  obtain ⟨m2, hm2⟩ : ∃ m, d2.length = m + 1 := ⟨d2.length - 1, by omega⟩
  unfold chunkData
  rw [hm1, hm2]
  simp only [chunkRun,
    if_neg (by omega : ¬ (d1.length ≤ cfg.maxSize)),
    if_neg (by omega : ¬ (d2.length ≤ cfg.maxSize)), List.head?_cons]
  rw [firstBoundary_congr tbl cfg d1 d2 h]
  congr 1
  have hnle := firstBoundary_le tbl cfg d2
  have e1 : d1.take (firstBoundary tbl cfg d2)
      = (d1.take cfg.maxSize).take (firstBoundary tbl cfg d2) := by
    rw [List.take_take, Nat.min_eq_left hnle]
  have e2 : d2.take (firstBoundary tbl cfg d2)
      = (d2.take cfg.maxSize).take (firstBoundary tbl cfg d2) := by
    rw [List.take_take, Nat.min_eq_left hnle]
  rw [e1, e2, h]

/-! ### Deduplication store -/

namespace Deduplication

structure ChunkStore where
  chunks : List (Nat × List UInt8)

def ChunkStore.get (store : ChunkStore) (hash : Nat) : Option (List UInt8) :=
  store.chunks.lookup hash

def ChunkStore.putUnique (store : ChunkStore) (hash : Nat) (data : List UInt8) : ChunkStore :=
  if store.get hash = some data then store else ⟨(hash, data) :: store.chunks⟩

/-- Storing an already-present chunk is a no-op (retrievability preserved). -/
theorem putUnique_retrievable (store : ChunkStore) (hash : Nat) (data : List UInt8)
    (h : store.get hash = some data) :
    (store.putUnique hash data).get hash = some data := by
  simp [ChunkStore.putUnique, h]

/-- A store insert either hits (no growth) or appends exactly one chunk.
(Corrects the previous revision, which claimed inserts never grow the store.) -/
theorem putUnique_growth (store : ChunkStore) (hash : Nat) (data : List UInt8) :
    (store.get hash = some data →
      (store.putUnique hash data).chunks.length = store.chunks.length) ∧
    (store.get hash ≠ some data →
      (store.putUnique hash data).chunks.length = store.chunks.length + 1) := by
  unfold ChunkStore.putUnique
  split
  · rename_i heq
    exact ⟨fun _ => rfl, fun hne => absurd heq hne⟩
  · rename_i hne
    exact ⟨fun heq => absurd heq hne, fun _ => rfl⟩

end Deduplication

end FastCDC
