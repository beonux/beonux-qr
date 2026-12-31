-- SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

/-!
The shortest row of bits (`modes` and `switch` in `src/code/bits.rs`).

The data is split into stretches, each written in one of three modes. Costs
are in sixths of a bit; a stretch ends on a whole bit. For all data, and for
any lengths of the characters and of the heads of the stretches, the costs
that the function keeps are those of the cheapest splits: no split is
cheaper, and one split costs exactly that.

The data is a list with the last byte first, because the function goes on
from what it knows about the bytes so far.
-/

namespace Qrc

variable {Byte : Type} (takes : Byte → Fin 3 → Bool) (sixths head : Fin 3 → Nat)

/-- The next whole bit, `div_ceil(6) * 6`. -/
def whole (cost : Nat) : Nat := (cost + 5) / 6 * 6

theorem whole_mono {a b : Nat} (h : a ≤ b) : whole a ≤ whole b := by
  unfold whole; omega

/-- A split of the data whose last byte is in a mode, and what it costs. -/
inductive Split : List Byte → Fin 3 → Nat → Prop
  | first (b : Byte) (m : Fin 3) : takes b m → Split [b] m (head m + sixths m)
  | same (b : Byte) (l : List Byte) (m : Fin 3) (c : Nat) :
      Split l m c → takes b m → Split (b :: l) m (c + sixths m)
  | next (b : Byte) (l : List Byte) (m n : Fin 3) (c : Nat) :
      Split l m c → takes b n → Split (b :: l) n (whole c + head n + sixths n)

def least : Option Nat → Option Nat → Option Nat
  | none, b => b
  | some a, none => some a
  | some a, some b => some (min a b)

/-- `switch`: going on in the mode, or a new stretch after any other. -/
def switch (kept : Fin 3 → Option Nat) (to : Fin 3) : Option Nat :=
  let new := fun (m : Fin 3) => (kept m).map (fun c => whole c + head to)
  least (kept to) (least (new 0) (least (new 1) (new 2)))

/-- The loop in `modes`: the costs before a byte, then with the byte. -/
def kept : List Byte → Fin 3 → Option Nat
  | [], _ => none
  | b :: l, m =>
    let before := match l with
      | [] => some (head m)
      | _ :: _ => switch head (kept l) m
    if takes b m then before.map (· + sixths m) else none

theorem least_left {a b : Option Nat} {x : Nat} (h : ∃ k, a = some k ∧ k ≤ x) :
    ∃ k, least a b = some k ∧ k ≤ x := by
  obtain ⟨k, rfl, hk⟩ := h
  cases b with
  | none => exact ⟨k, rfl, hk⟩
  | some b => exact ⟨min k b, rfl, by omega⟩

theorem least_right {a b : Option Nat} {x : Nat} (h : ∃ k, b = some k ∧ k ≤ x) :
    ∃ k, least a b = some k ∧ k ≤ x := by
  obtain ⟨k, rfl, hk⟩ := h
  cases a with
  | none => exact ⟨k, rfl, hk⟩
  | some a => exact ⟨min a k, rfl, by omega⟩

theorem least_is_one {a b : Option Nat} {k : Nat} (h : least a b = some k) :
    a = some k ∨ b = some k := by
  cases a with
  | none => exact Or.inr h
  | some a =>
    cases b with
    | none => exact Or.inl h
    | some b =>
      simp only [least, Option.some.injEq] at h
      rcases Nat.le_total a b with ab | ab
      · left; rw [Nat.min_eq_left ab] at h; rw [h]
      · right; rw [Nat.min_eq_right ab] at h; rw [h]

theorem switch_stays (kept : Fin 3 → Option Nat) (to : Fin 3) (c : Nat)
    (h : ∃ k, kept to = some k ∧ k ≤ c) : ∃ k, switch head kept to = some k ∧ k ≤ c :=
  least_left h

theorem switch_changes (kept : Fin 3 → Option Nat) (m to : Fin 3) (c : Nat)
    (h : ∃ k, kept m = some k ∧ k ≤ c) :
    ∃ k, switch head kept to = some k ∧ k ≤ whole c + head to := by
  obtain ⟨k, hk, kc⟩ := h
  have new : ∃ j, (kept m).map (fun c => whole c + head to) = some j ∧ j ≤ whole c + head to :=
    ⟨whole k + head to, by simp [hk], by have := whole_mono kc; omega⟩
  apply least_right
  match m with
  | 0 => exact least_left new
  | 1 => exact least_right (least_left new)
  | 2 => exact least_right (least_right new)

/-- No split is cheaper than what the function keeps. -/
theorem no_split_is_cheaper (l : List Byte) (m : Fin 3) (c : Nat)
    (s : Split takes sixths head l m c) :
    ∃ k, kept takes sixths head l m = some k ∧ k ≤ c := by
  induction s with
  | first b m t => exact ⟨head m + sixths m, by simp [kept, t], Nat.le_refl _⟩
  | same b l m c s t ih =>
    cases l with
    | nil => cases s
    | cons a l =>
      obtain ⟨k, hk, kc⟩ := switch_stays head _ m c ih
      exact ⟨k + sixths m, by rw [kept]; simp [t, hk], by omega⟩
  | next b l m n c s t ih =>
    cases l with
    | nil => cases s
    | cons a l =>
      obtain ⟨k, hk, kc⟩ := switch_changes head _ m n c ih
      exact ⟨k + sixths n, by rw [kept]; simp [t, hk], by omega⟩

/-- What the function keeps is the cost of a split. -/
theorem some_split_costs_that (l : List Byte) : ∀ (m : Fin 3) (k : Nat),
    kept takes sixths head l m = some k → Split takes sixths head l m k := by
  induction l with
  | nil => intro m k h; simp [kept] at h
  | cons b l ih =>
    intro m k h
    by_cases t : takes b m
    · cases l with
      | nil =>
        simp [kept, t] at h
        rw [← h]
        exact .first b m t
      | cons a l =>
        rw [kept] at h
        simp only [t, ite_true, Option.map_eq_some_iff] at h
        obtain ⟨c, hc, rfl⟩ := h
        have change : ∀ n : Fin 3, (kept takes sixths head (a :: l) n).map
            (fun c => whole c + head m) = some c →
            Split takes sixths head (b :: a :: l) m (c + sixths m) := by
          intro n hn
          obtain ⟨d, hd, rfl⟩ := Option.map_eq_some_iff.mp hn
          exact .next b _ n m d (ih n d hd) t
        rcases least_is_one hc with hc | hc
        · exact .same b _ m c (ih m c hc) t
        rcases least_is_one hc with hc | hc
        · exact change 0 hc
        rcases least_is_one hc with hc | hc
        · exact change 1 hc
        · exact change 2 hc
    · cases l <;> simp [kept, t] at h

/-- The bits of a stretch in whole groups (`Mode::bits`) are the sixths of its
characters, rounded up: 8 bits, 11 for two, 10 for three. -/
theorem groups_are_sixths (n : Nat) :
    whole (48 * n) = 6 * (n * 8) ∧
    whole (33 * n) = 6 * (n / 2 * 11 + [0, 6].getD (n % 2) 0) ∧
    whole (20 * n) = 6 * (n / 3 * 10 + [0, 4, 7].getD (n % 3) 0) := by
  refine ⟨by unfold whole; omega, ?_, ?_⟩
  · rcases Nat.mod_two_eq_zero_or_one n with h | h <;> simp [h, whole] <;> omega
  · have : n % 3 = 0 ∨ n % 3 = 1 ∨ n % 3 = 2 := by omega
    rcases this with h | h | h <;> simp [h, whole] <;> omega

end Qrc
