-- SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

/-!
The short codes for the format and the version (`src/code/place.rs`), and the
padding (`pad` in `src/code/bits.rs`).
-/

namespace Qrc

/-- The 32 formats as they lie on the grid. A test in Rust compares them. -/
def formats : List Nat := [
  0x05412, 0x05125, 0x05E7C, 0x05B4B, 0x045F9, 0x040CE,
  0x04F97, 0x04AA0, 0x077C4, 0x072F3, 0x07DAA, 0x0789D,
  0x0662F, 0x06318, 0x06C41, 0x06976, 0x01689, 0x013BE,
  0x01CE7, 0x019D0, 0x00762, 0x00255, 0x00D0C, 0x0083B,
  0x0355F, 0x03068, 0x03F31, 0x03A06, 0x024B4, 0x02183,
  0x02EDA, 0x02BED
]

/-- The versions 7 to 40 as they lie on the grid. The same test compares them. -/
def versions : List Nat := [
  0x07C94, 0x085BC, 0x09A99, 0x0A4D3, 0x0BBF6, 0x0C762,
  0x0D847, 0x0E60D, 0x0F928, 0x10B78, 0x1145D, 0x12A17,
  0x13532, 0x149A6, 0x15683, 0x168C9, 0x177EC, 0x18EC4,
  0x191E1, 0x1AFAB, 0x1B08E, 0x1CC1A, 0x1D33F, 0x1ED75,
  0x1F250, 0x209D5, 0x216F0, 0x228BA, 0x2379F, 0x24B0B,
  0x2542E, 0x26A64, 0x27541, 0x28C69
]

/-- In how many of the lowest `n` bits two numbers differ. -/
def apart (a b : Nat) : Nat → Nat
  | 0 => 0
  | n + 1 => ((a ^^^ b) >>> n) % 2 + apart a b n

theorem formats_apart : formats.length = 32 ∧
    ∀ i < 32, ∀ j < i, 7 ≤ apart (formats.getD i 0) (formats.getD j 0) 15 := by
  decide +kernel

theorem versions_apart : versions.length = 34 ∧
    ∀ i < 34, ∀ j < i, 8 ≤ apart (versions.getD i 0) (versions.getD j 0) 18 := by
  decide +kernel

/-- What is read differs from `a` in some bits and from `b` in others: the
three distances of a triangle. -/
theorem triangle (a b seen n : Nat) : apart a b n ≤ apart a seen n + apart seen b n := by
  induction n with
  | zero => simp [apart]
  | succ n ih =>
    have h : ((a ^^^ b) >>> n) % 2 ≤ ((a ^^^ seen) >>> n) % 2 + ((seen ^^^ b) >>> n) % 2 := by
      have split : a ^^^ b = (a ^^^ seen) ^^^ (seen ^^^ b) := by
        calc a ^^^ b = a ^^^ b ^^^ (seen ^^^ seen) := by simp
          _ = _ := by ac_rfl
      rw [split, Nat.shiftRight_xor_distrib]
      have low : (((a ^^^ seen) >>> n) ^^^ ((seen ^^^ b) >>> n)) % 2 =
          (((a ^^^ seen) >>> n) % 2) ^^^ (((seen ^^^ b) >>> n) % 2) :=
        Nat.xor_mod_two_pow (n := 1)
      rw [low]
      rcases Nat.mod_two_eq_zero_or_one ((a ^^^ seen) >>> n) with p | p <;>
        rcases Nat.mod_two_eq_zero_or_one ((seen ^^^ b) >>> n) with q | q <;> simp [p, q]
    simp only [apart]
    omega

/-- Three wrong bits do not turn one format into another: every other format
is further away from what is seen. -/
theorem three_wrong_bits_of_a_format (i j seen : Nat) (hi : i < 32) (hj : j < 32)
    (other : i ≠ j) (few : apart (formats.getD i 0) seen 15 ≤ 3) :
    apart (formats.getD i 0) seen 15 < apart seen (formats.getD j 0) 15 := by
  have t := triangle (formats.getD i 0) (formats.getD j 0) seen 15
  have far : 7 ≤ apart (formats.getD i 0) (formats.getD j 0) 15 := by
    rcases Nat.lt_or_gt_of_ne other with h | h
    · rw [show apart (formats.getD i 0) (formats.getD j 0) 15 =
        apart (formats.getD j 0) (formats.getD i 0) 15 by simp [apart, Nat.xor_comm]]
      exact formats_apart.2 j hj i h
    · exact formats_apart.2 i hi j h
  omega

/-- The same for a version. -/
theorem three_wrong_bits_of_a_version (i j seen : Nat) (hi : i < 34) (hj : j < 34)
    (other : i ≠ j) (few : apart (versions.getD i 0) seen 18 ≤ 3) :
    apart (versions.getD i 0) seen 18 < apart seen (versions.getD j 0) 18 := by
  have t := triangle (versions.getD i 0) (versions.getD j 0) seen 18
  have far : 8 ≤ apart (versions.getD i 0) (versions.getD j 0) 18 := by
    rcases Nat.lt_or_gt_of_ne other with h | h
    · rw [show apart (versions.getD i 0) (versions.getD j 0) 18 =
        apart (versions.getD j 0) (versions.getD i 0) 18 by simp [apart, Nat.xor_comm]]
      exact versions_apart.2 j hj i h
    · exact versions_apart.2 i hi j h
  omega

/-- The format of a Micro QR code is that of a large one under another mask,
0x4445 in place of 0x5412. The same test compares them. -/
def microFormats : List Nat := formats.map (· ^^^ (0x5412 ^^^ 0x4445))

/-- So they lie as far apart as the others. -/
theorem micro_formats_apart : microFormats.length = 32 ∧
    ∀ i < 32, ∀ j < i, 7 ≤ apart (microFormats.getD i 0) (microFormats.getD j 0) 15 := by
  decide +kernel

/-- Three wrong bits do not turn one Micro format into another. -/
theorem three_wrong_bits_of_a_micro_format (i j seen : Nat) (hi : i < 32) (hj : j < 32)
    (other : i ≠ j) (few : apart (microFormats.getD i 0) seen 15 ≤ 3) :
    apart (microFormats.getD i 0) seen 15 < apart seen (microFormats.getD j 0) 15 := by
  have t := triangle (microFormats.getD i 0) (microFormats.getD j 0) seen 15
  have far : 7 ≤ apart (microFormats.getD i 0) (microFormats.getD j 0) 15 := by
    rcases Nat.lt_or_gt_of_ne other with h | h
    · rw [show apart (microFormats.getD i 0) (microFormats.getD j 0) 15 =
        apart (microFormats.getD j 0) (microFormats.getD i 0) 15 by simp [apart, Nat.xor_comm]]
      exact micro_formats_apart.2 j hj i h
    · exact micro_formats_apart.2 i hi j h
  omega

/-! The padding. `bits` bits take `(bits + 7) / 8` bytes. -/

/-- The zeros that end the row. -/
def zeros (words bits : Nat) : Nat := min (words * 8 - bits) 4

/-- The row with its zeros never takes more bytes than there are, so the
subtraction `words - filled` in `pad` cannot go below zero, and the bytes that
it adds bring the total to exactly `words`. -/
theorem padding_fits (words bits : Nat) (fits : bits ≤ words * 8) :
    (bits + zeros words bits + 7) / 8 ≤ words ∧
    (bits + zeros words bits + 7) / 8 + (words - (bits + zeros words bits + 7) / 8) = words := by
  unfold zeros
  omega

/-- Fewer than four zeros end the row only when it then fills every byte. -/
theorem few_zeros_mean_full (words bits : Nat) (fits : bits ≤ words * 8)
    (few : zeros words bits < 4) : bits + zeros words bits = words * 8 := by
  unfold zeros at *
  omega

end Qrc
