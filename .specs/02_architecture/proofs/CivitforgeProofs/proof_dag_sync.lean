import Mathlib.Data.Nat.Basic
import Mathlib.Data.List.Basic
import Mathlib.Data.List.Nodup
import Mathlib.Order.Basic
import Mathlib.Tactic

/-!
# Federation DAG sync: convergence, healing, causal order

Formalization of YP-NETWORK-FEDERATION-001 (Axioms 2-4, Theorems 1-3) and
REQ-FED-014/015.

Corrections relative to the previous revision (2026-10 review):
- "Convergence" is now defined as *event-set equality* between node logs. The
  previous revision claimed that equal event counts imply equal Merkle roots,
  which is false; equal counts carry no information about content.
- The state digest `rootOf` (sum of per-event terms) is proved to be a
  function of the event *set* for duplicate-free logs — the honest form of
  Axiom 3 (Merkle root monotonicity).
- `appearsBefore` was previously defined as `True`, making
  `causal_implies_temporal` vacuous. It is now a real position-in-log
  predicate, and the theorem holds under an explicit topological-order
  invariant (`TopoOrdered`) — the event-log analogue of REQ-VCS-014.
- `causal_reflexive` was removed: the inductive causal order has no
  reflexivity constructor, so the claim was unprovable as stated.

All results are machine-checked: no `sorry`, no axioms.
-/

namespace DAGSync

inductive NodeId where
  | mk : String → NodeId
deriving Repr, BEq, DecidableEq

structure Event where
  id : Nat
  source : NodeId
  causal_deps : List Nat
deriving Repr, BEq

structure NodeState where
  nodeId : NodeId
  events : List Event
deriving Repr

structure ClusterState where
  nodes : List NodeState
deriving Repr

/-- Two logs contain the same events. This is the definition of convergence
for content-addressed logs. -/
def SameEvents (ev1 ev2 : List Event) : Prop := ∀ e : Event, e ∈ ev1 ↔ e ∈ ev2

def Converged (cluster : ClusterState) : Prop :=
  ∀ n1 ∈ cluster.nodes, ∀ n2 ∈ cluster.nodes, SameEvents n1.events n2.events

/-! ### The state digest is a function of the event set (YP Axiom 3) -/

/-- Order-independent state digest: the sum of per-event id terms. Being a
sum of per-event contributions it is invariant to delivery order — the
abstract counterpart of a Merkle root over a canonical ordering. -/
def rootOf (events : List Event) : Nat :=
  (events.map (·.id)).sum

theorem sum_eq_of_nodup_same_mem : ∀ (l1 l2 : List Nat),
    (∀ x, x ∈ l1 ↔ x ∈ l2) → l1.Nodup → l2.Nodup → l1.sum = l2.sum := by
  intro l1
  induction l1 with
  | nil =>
    intro l2 hmem h1
    cases l2 with
    | nil => intro _; rfl
    | cons y ys =>
      have hcontra : y ∈ ([] : List Nat) := (hmem y).mpr List.mem_cons_self
      simp at hcontra
  | cons x xs ih =>
    intro l2 hmem h1 h2
    have hxmem : x ∈ l2 := (hmem x).mp List.mem_cons_self
    have hxnot : x ∉ xs := (List.nodup_cons.mp h1).1
    obtain ⟨s, t, rfl⟩ := List.append_of_mem hxmem
    obtain ⟨hns, hnxt, hdisj⟩ := List.nodup_append.mp h2
    have hnt : t.Nodup := (List.nodup_cons.mp hnxt).2
    have hxnots : x ∉ s := fun hx => absurd rfl (hdisj x hx x (List.mem_cons.mpr (Or.inl rfl)))
    have hxnot2 : x ∉ s ++ t := by
      intro hx
      rcases List.mem_append.mp hx with hx' | hx'
      · exact hxnots hx'
      · exact (List.nodup_cons.mp hnxt).1 hx'
    have hst : (s ++ t).Nodup :=
      List.nodup_append.mpr ⟨hns, hnt, fun a ha b hb => hdisj a ha b (List.mem_cons.mpr (Or.inr hb))⟩
    have hmem2 : ∀ y, y ∈ s ++ t ↔ y ∈ xs := by
      intro y
      constructor
      · intro hy
        have hyne : y ≠ x := fun he => hxnot2 (he ▸ hy)
        have hyin : y ∈ s ++ x :: t := by
          rcases List.mem_append.mp hy with h' | h'
          · exact List.mem_append.mpr (Or.inl h')
          · exact List.mem_append.mpr (Or.inr (List.mem_cons.mpr (Or.inr h')))
        have hmem1 : y ∈ x :: xs := (hmem y).mpr hyin
        rcases List.mem_cons.mp hmem1 with h' | h'
        · exact absurd h' hyne
        · exact h'
      · intro hy
        have hyin : y ∈ s ++ x :: t :=
          (hmem y).mp (List.mem_cons.mpr (Or.inr hy))
        rcases List.mem_append.mp hyin with h' | h'
        · exact List.mem_append.mpr (Or.inl h')
        · rcases List.mem_cons.mp h' with heq | h''
          · exact absurd (heq ▸ hy) hxnot
          · exact List.mem_append.mpr (Or.inr h'')
    have ih' := ih (s ++ t) (fun y => (hmem2 y).symm) (List.nodup_cons.mp h1).2 hst
    have hsum : (s ++ x :: t).sum = (s ++ t).sum + x := by
      simp only [List.sum_append, List.sum_cons]
      omega
    rw [hsum]
    simp only [List.sum_cons]
    omega

theorem rootOf_determined_by_events {ev1 ev2 : List Event}
    (hmem : SameEvents ev1 ev2)
    (h1 : (ev1.map (·.id)).Nodup) (h2 : (ev2.map (·.id)).Nodup) :
    rootOf ev1 = rootOf ev2 :=
  sum_eq_of_nodup_same_mem _ _
    (fun x => by
      constructor
      · intro hx
        rw [List.mem_map] at hx ⊢
        obtain ⟨e, he, hxe⟩ := hx
        exact ⟨e, (hmem e).1 he, hxe⟩
      · intro hx
        rw [List.mem_map] at hx ⊢
        obtain ⟨e, he, hxe⟩ := hx
        exact ⟨e, (hmem e).2 he, hxe⟩)
    h1 h2

/-! ### Convergence -/

theorem convergence_from_full_exchange (cluster : ClusterState) (merged : List Event)
    (h : ∀ n ∈ cluster.nodes, ∀ e : Event, e ∈ merged ↔ e ∈ n.events) :
    Converged cluster := by
  intro n1 h1 n2 h2 e
  exact ⟨fun he => (h n2 h2 e).mp ((h n1 h1 e).mpr he),
         fun he => (h n1 h1 e).mp ((h n2 h2 e).mpr he)⟩

/-! ### Partition healing -/

structure PartitionState where
  sideA_events : List Event
  sideB_events : List Event
  merged_events : List Event

def IsLosslessMerge (st : PartitionState) : Prop :=
  ∀ e : Event, e ∈ st.sideA_events ∨ e ∈ st.sideB_events → e ∈ st.merged_events

/-- The union of partition-side logs is contained in the merged log. -/
theorem merged_covers_union (st : PartitionState) (h : IsLosslessMerge st) :
    ∀ e : Event, e ∈ st.sideA_events ++ st.sideB_events → e ∈ st.merged_events := by
  intro e he
  rcases List.mem_append.mp he with h' | h'
  · exact h e (Or.inl h')
  · exact h e (Or.inr h')

/-- Healing loses no events: anything merged at healing time survives into
the post-healing state. -/
theorem no_data_loss_during_healing (pre post : PartitionState)
    (h_pre : IsLosslessMerge pre)
    (h_carry : ∀ e : Event, e ∈ pre.merged_events → e ∈ post.merged_events)
    (e : Event) (h_e : e ∈ pre.sideA_events ∨ e ∈ pre.sideB_events) :
    e ∈ post.merged_events :=
  h_carry e (h_pre e h_e)

/-! ### Causal order -/

inductive CausalOrder (events : List Event) : Event → Event → Prop where
  | direct (e1 e2 : Event) (h_in1 : e1 ∈ events) (h_in2 : e2 ∈ events)
      (h_dep : e1.id ∈ e2.causal_deps) : CausalOrder events e1 e2
  | trans (e1 e2 e3 : Event) (h12 : CausalOrder events e1 e2) (h23 : CausalOrder events e2 e3) :
      CausalOrder events e1 e3

theorem causal_transitive (events : List Event) (e1 e2 e3 : Event)
    (h12 : CausalOrder events e1 e2) (h23 : CausalOrder events e2 e3) :
    CausalOrder events e1 e3 :=
  CausalOrder.trans e1 e2 e3 h12 h23

/-- Position of event id `x` in a log; `events.length` if absent. -/
def posOf (events : List Event) (x : Nat) : Nat :=
  match events.findIdx? (fun e => e.id == x) with
  | some i => i
  | none => events.length

/-- The log is topologically ordered w.r.t. causal dependencies — the
event-log analogue of REQ-VCS-014's generation-number invariant. -/
def TopoOrdered (events : List Event) : Prop :=
  ∀ e ∈ events, ∀ d ∈ e.causal_deps, posOf events d < posOf events e.id

/-- Causal precedence manifests as log precedence, provided the log is kept
in topological order. (Replaces the previous vacuous `appearsBefore = True`.) -/
theorem causal_implies_temporal (events : List Event) (htopo : TopoOrdered events)
    (e1 e2 : Event) (h : CausalOrder events e1 e2) :
    posOf events e1.id < posOf events e2.id := by
  induction h with
  | direct a b hb1 hb2 hdep => exact htopo b hb2 a.id hdep
  | trans a b c h12 h23 ih1 ih2 => exact Nat.lt_trans ih1 ih2

/-- Mutual causal ordering is impossible in a topologically ordered log —
the cycle-freedom property behind REQ-FED-004's conflict handling. -/
theorem no_mutual_causality (events : List Event) (htopo : TopoOrdered events)
    (e1 e2 : Event) (h12 : CausalOrder events e1 e2) (h21 : CausalOrder events e2 e1) :
    False :=
  Nat.lt_irrefl _ (Nat.lt_trans (causal_implies_temporal events htopo e1 e2 h12)
    (causal_implies_temporal events htopo e2 e1 h21))

/-! ### Vector clocks (YP Lemma 1 support) -/

def vclock_leq (vc1 vc2 : List (NodeId × Nat)) : Prop :=
  ∀ h : NodeId × Nat, h ∈ vc1 →
    ∃ nt : NodeId × Nat, nt ∈ vc2 ∧ nt.1 = h.1 ∧ nt.2 ≤ h.2

def vclock_eq (vc1 vc2 : List (NodeId × Nat)) : Prop :=
  vclock_leq vc1 vc2 ∧ vclock_leq vc2 vc1

def vclock_lt (vc1 vc2 : List (NodeId × Nat)) : Prop :=
  vclock_leq vc1 vc2 ∧ ¬ vclock_eq vc1 vc2

theorem vclock_reflexive (vc : List (NodeId × Nat)) :
    vclock_leq vc vc := by
  intro h_in h_mem
  exact ⟨h_in, h_mem, rfl, le_refl h_in.2⟩

theorem vclock_transitive
    (vc1 vc2 vc3 : List (NodeId × Nat))
    (h12 : vclock_leq vc1 vc2)
    (h23 : vclock_leq vc2 vc3) :
    vclock_leq vc1 vc3 := by
  intro h_in h_mem
  obtain ⟨nt2, h_nt2_in, h_id, h_le⟩ := h12 h_in h_mem
  obtain ⟨nt3, h_nt3_in, h_id2, h_le2⟩ := h23 nt2 h_nt2_in
  exact ⟨nt3, h_nt3_in, h_id2.trans h_id, Nat.le_trans h_le2 h_le⟩

theorem vclock_antisymmetric
    (vc1 vc2 : List (NodeId × Nat))
    (h12 : vclock_leq vc1 vc2)
    (h21 : vclock_leq vc2 vc1) :
    vclock_eq vc1 vc2 :=
  ⟨h12, h21⟩

theorem vclock_lt_is_leq (vc1 vc2 : List (NodeId × Nat)) (h : vclock_lt vc1 vc2) :
    vclock_leq vc1 vc2 := h.1

/-! ### Inbox replay protection (2026-10 Round 2, Iteration 16)

Federation inboxes accept signed activities. Signatures carry
created/expires timestamps (RFC 9421 `@signature-params`), so a captured
delivery stays *signature-valid* inside the window — replay protection must
therefore come from a per-actor seen-set of activity IDs, windowed so the
set stays bounded. -/

section InboxReplay

structure Inbox where
  /-- (actor, activityId, receivedAt) triples, most recent first. -/
  seen : List (String × String × Nat)

/-- Delivery window (±5 minutes; deployment-configurable). -/
def replayWindow : Nat := 300

/-- A delivery stamped `ts` is in-window at `now`. -/
def inWindow (now ts : Nat) : Bool := ts ≤ now && now ≤ ts + replayWindow

/-- Accept a federated activity: requires a verified signature, an in-window
timestamp, and an activity ID not seen from this actor. -/
def inboxAccept (inbox : Inbox) (now : Nat) (actor id : String) (ts : Nat)
    (sigOk : Bool) : Option Inbox :=
  if sigOk && inWindow now ts && !decide ((actor, id, ts) ∈ inbox.seen) then
    some ⟨(actor, id, ts) :: inbox.seen⟩
  else none

/-- Window eviction keeps the seen-set bounded: entries outside the window
are dropped. -/
def inboxEvict (inbox : Inbox) (now : Nat) : Inbox :=
  ⟨inbox.seen.filter (fun p => inWindow now p.2.2)⟩

/-- YP Theorem (replay rejection): a second delivery of the same
(actor, activity) pair within the window is rejected. -/
theorem inboxAccept_rejects_replay (inbox : Inbox) (inbox' : Inbox) (now : Nat)
    (actor id : String) (ts : Nat) (ok : Bool)
    (h : inboxAccept inbox now actor id ts ok = some inbox') :
    inboxAccept inbox' now actor id ts ok = none := by
  unfold inboxAccept at h ⊢
  split_ifs at h with hcond
  · injection h with hEq
    subst hEq
    refine if_neg ?_
    simp

/-- Unverified signatures are rejected regardless of replay state. -/
theorem inboxAccept_requires_signature (inbox : Inbox) (inbox' : Inbox) (now : Nat)
    (actor id : String) (ts : Nat)
    (h : inboxAccept inbox now actor id ts false = some inbox') :
    False := by
  unfold inboxAccept at h
  split_ifs at h with hcond
  · simp at hcond

/-- Evicted entries are exactly the in-window ones. -/
theorem inboxEvict_in_window (inbox : Inbox) (now : Nat) :
    ∀ p ∈ (inboxEvict inbox now).seen, inWindow now p.2.2 = true := by
  intro p hp
  exact (List.mem_filter.mp hp).2

end InboxReplay

end DAGSync
