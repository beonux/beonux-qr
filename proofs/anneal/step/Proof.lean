-- SPDX-FileCopyrightText: 2022-2026 QRC contributors
-- SPDX-License-Identifier: Apache-2.0 OR MIT

module
prelude
public import Expected
import Anneal.MirWp
import Anneal.MirSymExec
import Anneal.MirSymExec.SymTree
import Anneal.MirSymExecCall
import Anneal.AiPcc.MirBridge
import Init.Data.BitVec.Bootstrap
import Init.Data.BitVec.Lemmas
import Init.Data.Int.Pow
import Init.Data.Nat.Bitwise.Lemmas
import Init.Data.Nat.Lemmas
import Init.RCases
import Init.Omega
import Init.SimpLemmas
import Init.Tactics

namespace Proof

open Trusted.MirAst Trusted.MirSemantics
open Anneal.MirWp Anneal.MirTotal Anneal.MirSymExec Anneal.MirSymExec.SymTree
  Anneal.MirSymExecCall Spec

/-! ## What the compiled function computes -/

noncomputable def v (i : Nat) : SymScalar := .var i .i32 false
noncomputable def one : SymScalar := .lit ⟨.i32, true, BitVec.ofNat 128 1⟩
noncomputable def twice : SymScalar := .shift .shl (v 0) one
noncomputable def high : SymScalar := .shift .shr (v 0) (v 1)
noncomputable def off : SymScalar := .binOp .mul high (v 2)
noncomputable def left : SymScalar := .binOp .bitXor twice off
noncomputable def args3 : List SymVal := [.scalar (v 0), .scalar (v 1), .scalar (v 2)]

theorem run_step :
    symRunSteps Captured.body_0 60 (symEntry Captured.body_0 args3) = .ret (.scalar left) := rfl

/-! ## Whole numbers in a `u32` -/

/-- A `u32` holding `n`. -/
def num (n : Nat) : ScalarVal := ⟨.i32, false, BitVec.ofNat 128 n⟩

theorem mod32 : intWidthModulus .i32 = 4294967296 := by decide

theorem toNat_small {n : Nat} (h : n < 4294967296) : (BitVec.ofNat 128 n).toNat = n := by
  rw [BitVec.toNat_ofNat]; exact Nat.mod_eq_of_lt (Nat.lt_trans h (by decide))

theorem bound {n : Nat} (h : n < 4294967296) :
    (BitVec.ofNat 128 n).toNat < intWidthModulus .i32 := by
  rw [toNat_small h, mod32]; exact h

theorem fits_val {n : Nat} (h : n < 4294967296) :
    checkVal (number n) (.int .i32 false) = true := by
  have := checkVal_scalar_truncateBits .i32 false (BitVec.ofNat 128 n)
  rw [truncateBits_of_toNat_lt (bound h)] at this
  exact this

theorem v_eval {env : SymEnv} {i n : Nat} (h : n < 4294967296) (he : env i = number n) :
    (v i).eval env = num n := by
  have := symScalar_var_eval (env := env) (id := i) (w := .i32) (s := false)
    (by rw [he]; exact fits_val h)
  rw [he] at this
  exact Val.scalar.inj this

theorem twice_eval {env : SymEnv} {r : Nat} (e : (v 0).eval env = num r)
    (h : 2 * r < 4294967296) : twice.eval env = num (2 * r) := by
  have lit : one.eval env = ⟨.i32, true, BitVec.ofNat 128 1⟩ := symScalar_lit_eval rfl
  have hr : r < 4294967296 := by omega
  rw [twice, SymScalar.eval, e, lit, num, evalBinOpComp_eq,
    evalBinOp_shl_unsigned_signed_rhs_eq _ _ (bound hr) (by decide), toNat_small hr]
  have s : Nat.mod (BitVec.ofNat 128 1).toNat IntWidth.i32.bitWidth = 1 := by decide
  have m : Nat.mod (Nat.shiftLeft r 1) (intWidthModulus .i32) = 2 * r := by
    have : Nat.shiftLeft r 1 = 2 * r := rfl
    rw [this, mod32]; exact Nat.mod_eq_of_lt h
  rw [s, m]
  rfl

theorem high_eval {env : SymEnv} {r t : Nat} (e0 : (v 0).eval env = num r)
    (e1 : (v 1).eval env = num t) (hr : r < 4294967296) (ht : t ≤ 30) :
    high.eval env = num (r / 2 ^ t) := by
  have ht' : t < 4294967296 := by omega
  rw [high, SymScalar.eval, e0, e1, num, num, evalBinOpComp_eq,
    evalBinOp_shr_unsigned_eq _ _ (bound hr) (bound ht'), toNat_small hr, toNat_small ht']
  have s : Nat.mod t IntWidth.i32.bitWidth = t :=
    Nat.mod_eq_of_lt (Nat.lt_of_le_of_lt ht (by decide))
  have d : Nat.shiftRight r t = r / 2 ^ t := Nat.shiftRight_eq_div_pow r t
  rw [s, d]
  rfl

theorem off_eval {env : SymEnv} {b p : Nat} (e : high.eval env = num b)
    (e2 : (v 2).eval env = num p) (hb : b < 4294967296) (hp : p < 4294967296)
    (h : b * p < 4294967296) : off.eval env = num (b * p) := by
  rw [off, SymScalar.eval, e, e2, num, num, evalBinOpComp_eq,
    evalBinOp_mul_unsigned_eq _ (bound hb) (bound hp), toNat_small hb, toNat_small hp, mod32]
  have m : Nat.mod (b * p) 4294967296 = b * p := Nat.mod_eq_of_lt h
  rw [m]
  rfl

theorem left_eval {env : SymEnv} {a b : Nat} (ea : twice.eval env = num a)
    (eb : off.eval env = num b) (ha : a < 4294967296) (hb : b < 4294967296) :
    left.eval env = num (Nat.xor a b) := by
  have w : Anneal.AiPcc.modPow2 (Anneal.MirTotal.bitWidthComp .i32) = 4294967296 := by decide
  rw [left, SymScalar.eval, ea, eb, num, num, evalBinOpComp_eq,
    Anneal.AiPcc.evalBinOp_uint_bitXor (by rw [toNat_small ha, w]; exact ha)
      (by rw [toNat_small hb, w]; exact hb), toNat_small ha, toNat_small hb]
  rfl

/-! ## The claim -/

/-- Two numbers whose highest bit is the same leave a shorter one. -/
theorem shorter {a b k : Nat} (ha : 2 ^ k ≤ a) (ha' : a < 2 ^ (k + 1)) (hb : 2 ^ k ≤ b)
    (hb' : b < 2 ^ (k + 1)) : a ^^^ b < 2 ^ k := by
  have pos : 0 < 2 ^ k := Nat.two_pow_pos k
  have q : ∀ n, 2 ^ k ≤ n → n < 2 ^ (k + 1) → n / 2 ^ k = 1 := fun n l h =>
    Nat.div_eq_of_lt_le (by omega) (by rw [Nat.pow_succ] at h; omega)
  have z : (a ^^^ b) / 2 ^ k = 0 := by
    rw [Nat.xor_div_two_pow, q a ha ha', q b hb hb']
    rfl
  have whole := Nat.div_add_mod (a ^^^ b) (2 ^ k)
  rw [z, Nat.mul_zero, Nat.zero_add] at whole
  rw [← whole]
  exact Nat.mod_lt _ pos

theorem ok3 {a b c : Nat} (ha : a < 4294967296) (hb : b < 4294967296) (hc : c < 4294967296) :
    ValidEntryArgs Captured.body_0 [number a, number b, number c] :=
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits_val ha,
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits_val hb,
  checkArgsMatch_cons_iff.mpr ⟨_, _, rfl, fits_val hc, rfl⟩⟩⟩

theorem step_runs {r t p : Nat} (ht : t ≤ 30) (hr : r < 2 ^ (t + 1)) (hp : p < 2 ^ (t + 2)) :
    Returns Captured.program 0 [number r, number t, number p]
      (number (Nat.xor (2 * r) (if 2 ^ t ≤ r then p else 0))) := by
  have big : 2 ^ (t + 2) ≤ 4294967296 := Nat.pow_le_pow_right (i := t + 2) (j := 32) (by decide) (by omega)
  have e2 : 2 ^ (t + 2) = 2 * 2 ^ (t + 1) := by rw [Nat.pow_succ 2 (t + 1), Nat.mul_comm]
  have e1 : 2 ^ (t + 1) = 2 * 2 ^ t := by rw [Nat.pow_succ, Nat.mul_comm]
  have r32 : r < 4294967296 := by omega
  have t32 : t < 4294967296 := by omega
  have p32 : p < 4294967296 := by omega
  let env : SymEnv := fun i => match i with | 0 => number r | 1 => number t | _ => number p
  have v0 : (v 0).eval env = num r := v_eval r32 rfl
  have v1 : (v 1).eval env = num t := v_eval t32 rfl
  have v2 : (v 2).eval env = num p := v_eval p32 rfl
  have eargs : args3.map (SymVal.eval env) = [number r, number t, number p] := by
    dsimp only [args3, List.map, SymVal.eval]
    rw [v0, v1, v2]; rfl
  have one_or_none : r / 2 ^ t * p = if 2 ^ t ≤ r then p else 0 := by
    split
    · have : r / 2 ^ t = 1 := Nat.div_eq_of_lt_le (by omega) (by omega)
      rw [this, Nat.one_mul]
    · have : r / 2 ^ t = 0 := Nat.div_eq_of_lt (by omega)
      rw [this, Nat.zero_mul]
  have off32 : r / 2 ^ t * p < 4294967296 := by rw [one_or_none]; split <;> omega
  have h32 : r / 2 ^ t < 4294967296 := Nat.lt_of_le_of_lt (Nat.div_le_self _ _) r32
  have o : (SymVal.scalar left).eval env =
      number (Nat.xor (2 * r) (if 2 ^ t ≤ r then p else 0)) := by
    rw [← one_or_none]
    exact congrArg Val.scalar (left_eval (twice_eval v0 (by omega))
      (off_eval (high_eval v0 v1 r32 ht) v2 h32 p32 off32) (by omega) off32)
  have b := (symRunSteps_entry_behavior (p := Captured.program) (defId := 0)
    rfl rfl env (by rw [eargs]; exact ok3 r32 t32 p32) run_step).2.2.1
  rw [eargs, o] at b
  exact b

theorem all : divides Captured.program := by
  refine ⟨0, ⟨_, rfl, by decide⟩, fun r t p ht hr lo hp => ⟨_, step_runs ht hr hp, rfl, ?_⟩⟩
  have e2 : 2 ^ (t + 1 + 1) = 2 * 2 ^ (t + 1) := by rw [Nat.pow_succ 2 (t + 1), Nat.mul_comm]
  have e1 : 2 ^ (t + 1) = 2 * 2 ^ t := by rw [Nat.pow_succ, Nat.mul_comm]
  split
  · exact shorter (by omega) (by omega) lo hp
  · have : Nat.xor (2 * r) 0 = 2 * r := Nat.xor_zero _
    rw [this]; omega

/-! ## No input at all makes it panic or run for ever -/

theorem step_safe : BodyVerified Captured.program 0 Captured.body_0 (fun _ => True) := by
  refine symRun_bodyVerified rfl rfl (symRunSteps_ret_symRun run_step) ?_
  intro xs valid _
  obtain ⟨a, _, rfl, ha, r⟩ := checkArgsMatch_cons_iff.mp valid
  obtain ⟨b, _, rfl, hb, r⟩ := checkArgsMatch_cons_iff.mp r
  obtain ⟨c, _, rfl, hc, r⟩ := checkArgsMatch_cons_iff.mp r
  cases checkArgsMatch_nil_iff.mp r
  let env : SymEnv := fun i => match i with | 0 => a | 1 => b | _ => c
  refine ⟨env, ?_⟩
  dsimp only [args3, List.map, SymVal.eval, v]
  rw [symScalar_var_eval (env := env) (id := 0) ha, symScalar_var_eval (env := env) (id := 1) hb,
    symScalar_var_eval (env := env) (id := 2) hc]
  rfl

public theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, all⟩
  intro id body found
  match id with
  | 0 =>
    have same : Captured.body_0 = body := Option.some.inj found
    subst body
    exact step_safe
  | _ + 1 => cases found

end Proof
