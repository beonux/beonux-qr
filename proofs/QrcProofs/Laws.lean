-- SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

import QrcProofs.Field

/-!
The laws that the proof about the error correction uses: `timesNat` stays
below 256, does not care about the order of its two numbers or about the
brackets, and distributes over the sum, which is exclusive or.
-/

namespace Qrc

theorem below : ∀ a < 256, ∀ b < 256, timesNat a b < 256 := by
  intro a _ b _
  unfold timesNat byteAt
  split
  · decide
  · exact Nat.mod_lt _ (by decide)

theorem commutes (a b : Nat) : timesNat a b = timesNat b a := by
  unfold timesNat
  rw [Nat.add_comm (byteAt logs a) (byteAt logs b)]
  simp only [Or.comm]

theorem zero_times (b : Nat) : timesNat 0 b = 0 := by simp [timesNat]

theorem times_zero (a : Nat) : timesNat a 0 = 0 := by simp [timesNat]

/-! Brackets: through the logarithms, which repeat after 255. -/

theorem logs_small : ∀ a < 256, byteAt logs a < 255 := by decide +kernel

theorem power_of_log : ∀ a < 256, a ≠ 0 → byteAt powers (byteAt logs a) = a := by
  decide +kernel

theorem powers_repeat : ∀ i < 510, byteAt powers i = byteAt powers (i % 255) := by
  decide +kernel

theorem log_of_power : ∀ i < 510, byteAt logs (byteAt powers i) = i % 255 := by
  decide +kernel

theorem powers_not_zero : ∀ i < 510, byteAt powers i ≠ 0 := by decide +kernel

theorem brackets (a b c : Nat) (ha : a < 256) (hb : b < 256) (hc : c < 256) :
    timesNat (timesNat a b) c = timesNat a (timesNat b c) := by
  by_cases a0 : a = 0
  · simp [a0, zero_times]
  by_cases b0 : b = 0
  · simp [b0, zero_times, times_zero]
  by_cases c0 : c = 0
  · simp [c0, times_zero]
  have la := logs_small a ha
  have lb := logs_small b hb
  have lc := logs_small c hc
  have ab : timesNat a b = byteAt powers (byteAt logs a + byteAt logs b) := by
    simp [timesNat, a0, b0]
  have bc : timesNat b c = byteAt powers (byteAt logs b + byteAt logs c) := by
    simp [timesNat, b0, c0]
  have nab := powers_not_zero (byteAt logs a + byteAt logs b) (by omega)
  have nbc := powers_not_zero (byteAt logs b + byteAt logs c) (by omega)
  rw [ab, bc]
  unfold timesNat
  simp only [nab, nbc, a0, c0, or_self, ite_false]
  rw [log_of_power _ (by omega), log_of_power _ (by omega),
    powers_repeat _ (by omega), powers_repeat (_ + (_ % 255)) (by omega)]
  congr 1
  omega

/-! The sum: through the definition, bit by bit. -/

theorem double_sum : ∀ x < 256, ∀ y < 256, double (x ^^^ y) = double x ^^^ double y := by
  decide +kernel

theorem double_below : ∀ x < 256, double x < 256 := by decide +kernel

theorem bit_sum (a b c i : Nat) :
    ((b ^^^ c) >>> i % 2) * a = (b >>> i % 2) * a ^^^ (c >>> i % 2) * a := by
  rw [Nat.shiftRight_xor_distrib]
  have h : ((b >>> i) ^^^ (c >>> i)) % 2 = (b >>> i % 2) ^^^ (c >>> i % 2) :=
    Nat.xor_mod_two_pow (n := 1)
  rw [h]
  rcases Nat.mod_two_eq_zero_or_one (b >>> i) with hb | hb <;>
    rcases Nat.mod_two_eq_zero_or_one (c >>> i) with hc | hc <;> simp [hb, hc]

/-- One step of `slow`. -/
def step (a b i sum : Nat) : Nat := double sum ^^^ (b >>> i % 2) * a

theorem step_below (a b i sum : Nat) (ha : a < 256) (hs : sum < 256) :
    step a b i sum < 256 := by
  unfold step
  have h : (b >>> i % 2) * a < 2 ^ 8 := by
    rcases Nat.mod_two_eq_zero_or_one (b >>> i) with h | h <;> simp [h] <;> omega
  exact Nat.xor_lt_two_pow (n := 8) (double_below sum hs) h

theorem step_sum (a b c i x y : Nat) (hx : x < 256) (hy : y < 256) :
    step a (b ^^^ c) i (x ^^^ y) = step a b i x ^^^ step a c i y := by
  unfold step
  rw [double_sum x hx y hy, bit_sum]
  ac_rfl

/-- `slow` from bit `n - 1` down. -/
def steps (a b : Nat) : List Nat → Nat
  | [] => 0
  | i :: rest => step a b i (steps a b rest)

theorem steps_below (a b : Nat) (ha : a < 256) (l : List Nat) : steps a b l < 256 := by
  induction l with
  | nil => simp [steps]
  | cons i rest ih => exact step_below a b i _ ha ih

theorem steps_sum (a b c : Nat) (ha : a < 256) (l : List Nat) :
    steps a (b ^^^ c) l = steps a b l ^^^ steps a c l := by
  induction l with
  | nil => simp [steps]
  | cons i rest ih =>
    simp only [steps]
    rw [ih, step_sum _ _ _ _ _ _ (steps_below a b ha rest) (steps_below a c ha rest)]

theorem slow_is_steps (a b : Nat) : slow a b = steps a b [0, 1, 2, 3, 4, 5, 6, 7] := rfl

theorem distributes (a b c : Nat) (ha : a < 256) (hb : b < 256) (hc : c < 256) :
    timesNat a (b ^^^ c) = timesNat a b ^^^ timesNat a c := by
  rw [times_is_multiplication a ha b hb, times_is_multiplication a ha c hc,
    times_is_multiplication a ha _ (Nat.xor_lt_two_pow (n := 8) hb hc)]
  simp only [slow_is_steps, steps_sum a b c ha]

end Qrc
