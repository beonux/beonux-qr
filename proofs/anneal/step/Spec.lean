-- SPDX-FileCopyrightText: 2022-2026 QRC contributors
-- SPDX-License-Identifier: Apache-2.0 OR MIT

module
prelude
public import Trusted.MirSemantics

@[expose] public section

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

/-- `id` is the number Anneal gave the function called `name`. -/
def Named (program : Program) (name : String) (id : Nat) : Prop :=
  ∃ body, Trusted.MirSemantics.getElem? program.bodies id = some body ∧
    body.identity = name

/-- Given `args`, function `id` returns `result`. -/
def Returns (program : Program) (id : Nat) (args : List Val) (result : Val) : Prop :=
  Behavior (entryProgForBody program id) { args := args }
    (.returned ⟨result, ⟨[]⟩⟩)

/-- A `u32` holding `n`. -/
def number (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩

/-- What one step of a division leaves of `rest`: twice as much, less `poly`
when bit `top` was set. Taking off is an exclusive or: no digit is carried. -/
def Left (got rest top poly : Nat) : Prop :=
  got = Nat.xor (2 * rest) (if 2 ^ top ≤ rest then poly else 0)

/-- For every `poly` of `top + 2` bits with the highest one set, and every
`rest` of `top + 1` bits, `step` returns what the division leaves, and that
has again `top + 1` bits at most. So the next step can begin. -/
def divides (program : Program) : Prop :=
  ∃ id, Named program "rust-path-v1::step" id ∧
    ∀ rest top poly : Nat, top ≤ 30 → rest < 2 ^ (top + 1) →
      2 ^ (top + 1) ≤ poly → poly < 2 ^ (top + 2) →
      ∃ got, Returns program id [number rest, number top, number poly] (number got) ∧
        Left got rest top poly ∧ got < 2 ^ (top + 1)

/-- What Anneal must establish. Nothing is asked of callers for safety. -/
def specs : Specs := ⟨fun _ _ => True, divides⟩

end Spec

end
