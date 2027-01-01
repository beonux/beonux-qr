-- SPDX-FileCopyrightText: 2027 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

/-!
The eight masks (`turns` in `src/code/mask.rs`).

The library works out twelve rows and twelve columns of each mask and uses them
again for the rest of the code. Here is why that is right for every module.
-/

namespace Qrc

/-- Whether mask `mask` turns the module in column `x`, row `y`. -/
def turns (mask x y : Nat) : Bool :=
  0 == match mask with
  | 0 => (x + y) % 2
  | 1 => y % 2
  | 2 => x % 3
  | 3 => (x + y) % 3
  | 4 => (x / 3 + y / 2) % 2
  | 5 => x * y % 2 + x * y % 3
  | 6 => (x * y % 2 + x * y % 3) % 2
  | _ => ((x + y) % 2 + x * y % 3) % 2

/-- The first twelve modules of the first twelve rows, mask by mask: one number
for each row, its lowest bit the first column. A test in Rust compares them. -/
def firstTurns : List Nat := [
  0x555, 0xAAA, 0x555, 0xAAA, 0x555, 0xAAA, 0x555, 0xAAA, 0x555, 0xAAA, 0x555, 0xAAA,
  0xFFF, 0x000, 0xFFF, 0x000, 0xFFF, 0x000, 0xFFF, 0x000, 0xFFF, 0x000, 0xFFF, 0x000,
  0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249, 0x249,
  0x249, 0x924, 0x492, 0x249, 0x924, 0x492, 0x249, 0x924, 0x492, 0x249, 0x924, 0x492,
  0x1C7, 0x1C7, 0xE38, 0xE38, 0x1C7, 0x1C7, 0xE38, 0xE38, 0x1C7, 0x1C7, 0xE38, 0xE38,
  0xFFF, 0x041, 0x249, 0x555, 0x249, 0x041, 0xFFF, 0x041, 0x249, 0x555, 0x249, 0x041,
  0xFFF, 0x1C7, 0x6DB, 0x555, 0xB6D, 0xC71, 0xFFF, 0x1C7, 0x6DB, 0x555, 0xB6D, 0xC71,
  0x555, 0xE38, 0xC71, 0xAAA, 0x1C7, 0x38E, 0x555, 0xE38, 0xC71, 0xAAA, 0x1C7, 0x38E
]

theorem these_are_the_masks : firstTurns.length = 96 ∧
    ∀ mask < 8, ∀ y < 12, ∀ x < 12,
      turns mask x y = (firstTurns.getD (12 * mask + y) 0).testBit x := by
  decide +kernel

theorem times_repeats (x y n : Nat) (h : n ∣ 12) :
    (x % 12) * (y % 12) % n = x * y % n := by
  rw [Nat.mul_mod, Nat.mod_mod_of_dvd x h, Nat.mod_mod_of_dvd y h, ← Nat.mul_mod]

/-- Every mask begins again after twelve modules, both ways. -/
theorem masks_repeat (mask x y : Nat) (h : mask < 8) :
    turns mask x y = turns mask (x % 12) (y % 12) := by
  have two := times_repeats x y 2 (by decide)
  have three := times_repeats x y 3 (by decide)
  have sum2 : (x % 12 + y % 12) % 2 = (x + y) % 2 := by omega
  have sum3 : (x % 12 + y % 12) % 3 = (x + y) % 3 := by omega
  have x3 : x % 12 % 3 = x % 3 := by omega
  have y2 : y % 12 % 2 = y % 2 := by omega
  have parts : (x % 12 / 3 + y % 12 / 2) % 2 = (x / 3 + y / 2) % 2 := by omega
  have cases : mask = 0 ∨ mask = 1 ∨ mask = 2 ∨ mask = 3 ∨ mask = 4 ∨ mask = 5 ∨
      mask = 6 ∨ mask = 7 := by omega
  rcases cases with h | h | h | h | h | h | h | h <;> subst h <;>
    simp only [turns, two, three, sum2, sum3, x3, y2, parts]

/-- A reader that turns the same modules again has the data as it was. -/
theorem turned_twice (dark : Bool) (mask x y : Nat) :
    ((dark ^^ turns mask x y) ^^ turns mask x y) = dark := by
  cases dark <;> cases turns mask x y <;> rfl

end Qrc
