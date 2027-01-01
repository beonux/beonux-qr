-- SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

import QrcProofs.Laws

/-!
The error correction of a block (`remainder` in `src/code/ecc.rs`).

A block with its check words, read as a polynomial, is zero at every root of
the generator, whatever the data and however long. This is what a reader
checks first, and what its repair of damaged words starts from.
-/

namespace Qrc

/-- `generator(degree)` for the degrees 5 to 30, without the leading 1. The
first two are for Micro QR codes only.
A test in Rust compares them. -/
def generators : List (List Nat) := [
  [31, 198, 63, 147, 116],
  [63, 1, 218, 32, 227, 38],
  [127, 122, 154, 164, 11, 68, 117],
  [255, 11, 81, 54, 239, 173, 200, 24],
  [226, 207, 158, 245, 235, 164, 232, 197, 37],
  [216, 194, 159, 111, 199, 94, 95, 113, 157, 193],
  [172, 130, 163, 50, 123, 219, 162, 248, 144, 116, 160],
  [68, 119, 67, 118, 220, 31, 7, 84, 92, 127, 213, 97],
  [137, 73, 227, 17, 177, 17, 52, 13, 46, 43, 83, 132, 120],
  [14, 54, 114, 70, 174, 151, 43, 158, 195, 127, 166, 210, 234, 163],
  [29, 196, 111, 163, 112, 74, 10, 105, 105, 139, 132, 151, 32, 134, 26],
  [59, 13, 104, 189, 68, 209, 30, 8, 163, 65, 41, 229, 98, 50, 36, 59],
  [119, 66, 83, 120, 119, 22, 197, 83, 249, 41, 143, 134, 85, 53, 125, 99, 79],
  [239, 251, 183, 113, 149, 175, 199, 215, 240, 220, 73, 82, 173, 75, 32, 67, 217, 146],
  [194, 8, 26, 146, 20, 223, 187, 152, 85, 115, 238, 133, 146, 109, 173, 138, 33, 172, 179],
  [152, 185, 240, 5, 111, 99, 6, 220, 112, 150, 69, 36, 187, 22, 228, 198, 121, 121, 165, 174],
  [44, 243, 13, 131, 49, 132, 194, 67, 214, 28, 89, 124, 82, 158, 244, 37, 236, 142, 82, 255, 89],
  [89, 179, 131, 176, 182, 244, 19, 189, 69, 40, 28, 137, 29, 123, 67, 253, 86, 218, 230, 26, 145, 245],
  [179, 68, 154, 163, 140, 136, 190, 152, 25, 85, 19, 3, 196, 27, 113, 198, 18, 130, 2, 120, 93, 41, 71],
  [122, 118, 169, 70, 178, 237, 216, 102, 115, 150, 229, 73, 130, 72, 61, 43, 206, 1, 237, 247, 127, 217, 144, 117],
  [245, 49, 228, 53, 215, 6, 205, 210, 38, 82, 56, 80, 97, 139, 81, 134, 126, 168, 98, 226, 125, 23, 171, 173, 193],
  [246, 51, 183, 4, 136, 98, 199, 152, 77, 56, 206, 24, 145, 40, 209, 117, 233, 42, 135, 68, 70, 144, 146, 77, 43, 94],
  [240, 61, 29, 145, 144, 117, 150, 48, 58, 139, 94, 134, 193, 105, 33, 169, 202, 102, 123, 113, 195, 25, 213, 6, 152, 164, 217],
  [252, 9, 28, 13, 18, 251, 208, 150, 103, 174, 100, 41, 167, 12, 247, 56, 117, 119, 233, 127, 181, 100, 121, 147, 176, 74, 58, 197],
  [228, 193, 196, 48, 170, 86, 80, 217, 54, 143, 79, 32, 88, 255, 87, 24, 15, 251, 85, 82, 201, 58, 112, 191, 153, 108, 132, 143, 170],
  [212, 246, 77, 73, 195, 192, 75, 98, 5, 70, 103, 177, 22, 217, 138, 51, 181, 246, 72, 25, 18, 46, 228, 74, 216, 195, 11, 106, 130, 150]
]

/-- The value at `root` of a polynomial that starts with `sum` and goes on
with the words, highest first. -/
def value (root sum : Nat) : List Nat → Nat
  | [] => sum
  | word :: rest => value root (timesNat sum root ^^^ word) rest

/-- What the loop in `remainder` does with one byte of the data. -/
def divide (generator rest : List Nat) (byte : Nat) : List Nat :=
  let factor := byte ^^^ rest.headD 0
  List.zipWith (fun r g => r ^^^ timesNat g factor) (rest.tail ++ [0]) generator

def remainder (generator data : List Nat) : List Nat :=
  data.foldl (divide generator) (List.replicate generator.length 0)

def Bytes (l : List Nat) : Prop := ∀ x ∈ l, x < 256

theorem xor_below {a b : Nat} (ha : a < 256) (hb : b < 256) : a ^^^ b < 256 :=
  Nat.xor_lt_two_pow (n := 8) ha hb

theorem distributes_right (a b c : Nat) (ha : a < 256) (hb : b < 256) (hc : c < 256) :
    timesNat (a ^^^ b) c = timesNat a c ^^^ timesNat b c := by
  rw [commutes _ c, distributes c a b hc ha hb, commutes c a, commutes c b]

theorem value_below (root : Nat) (hr : root < 256) (l : List Nat) :
    ∀ sum < 256, Bytes l → value root sum l < 256 := by
  induction l with
  | nil => intro sum hs _; exact hs
  | cons x rest ih =>
    intro sum hs hl
    exact ih _ (xor_below (below sum hs root hr) (hl x (by simp)))
      (fun y hy => hl y (by simp [hy]))

theorem value_append (root : Nat) (l m : List Nat) :
    ∀ sum, value root sum (l ++ m) = value root (value root sum l) m := by
  induction l with
  | nil => intro sum; rfl
  | cons x rest ih => intro sum; exact ih _

/-- The value of a sum is the sum of the values, here with the second
polynomial multiplied by `factor`. -/
theorem value_sum (root factor : Nat) (hr : root < 256) (hf : factor < 256) (l : List Nat) :
    ∀ (m : List Nat) (a b : Nat), l.length = m.length → a < 256 → b < 256 →
      Bytes l → Bytes m →
      value root (a ^^^ timesNat b factor)
          (List.zipWith (fun r g => r ^^^ timesNat g factor) l m) =
        value root a l ^^^ timesNat (value root b m) factor := by
  induction l with
  | nil =>
    intro m a b hlen _ _ _ _
    cases m with
    | nil => rfl
    | cons y m => simp at hlen
  | cons x l ih =>
    intro m a b hlen ha hb hl hm
    cases m with
    | nil => simp at hlen
    | cons y m =>
      have hx : x < 256 := hl x (by simp)
      have hy : y < 256 := hm y (by simp)
      have bf := below b hb factor hf
      have br := below b hb root hr
      have turn : timesNat (timesNat b factor) root = timesNat (timesNat b root) factor := by
        rw [brackets b factor root hb hf hr, commutes factor root,
          ← brackets b root factor hb hr hf]
      have start : timesNat (a ^^^ timesNat b factor) root ^^^ (x ^^^ timesNat y factor) =
          (timesNat a root ^^^ x) ^^^ timesNat (timesNat b root ^^^ y) factor := by
        rw [distributes_right a _ root ha bf hr, turn,
          distributes_right _ y factor br hy hf]
        ac_rfl
      simp only [List.zipWith_cons_cons, value]
      rw [start]
      exact ih m _ _ (by simpa using hlen) (xor_below (below a ha root hr) hx)
        (xor_below br hy) (fun z hz => hl z (by simp [hz])) (fun z hz => hm z (by simp [hz]))

theorem divide_length (g rest : List Nat) (byte : Nat) (h : rest.length = g.length)
    (hg : g ≠ []) : (divide g rest byte).length = g.length := by
  have := List.length_pos_iff.mpr hg
  simp [divide]
  omega

theorem zip_bytes (f : Nat) (hf : f < 256) (l : List Nat) : ∀ m, Bytes l → Bytes m →
    Bytes (List.zipWith (fun r g => r ^^^ timesNat g f) l m) := by
  induction l with
  | nil => intro m _ _ z hz; simp at hz
  | cons x l ih =>
    intro m hl hm z hz
    cases m with
    | nil => simp at hz
    | cons y m =>
      rcases List.mem_cons.mp hz with hz | hz
      · rw [hz]
        exact xor_below (hl x (by simp)) (below y (hm y (by simp)) f hf)
      · exact ih m (fun w hw => hl w (by simp [hw])) (fun w hw => hm w (by simp [hw])) z hz

theorem divide_bytes (g rest : List Nat) (byte : Nat) (hg : Bytes g) (hrest : Bytes rest)
    (hb : byte < 256) : Bytes (divide g rest byte) := by
  have hh : rest.headD 0 < 256 := by
    cases rest with
    | nil => decide
    | cons h t => exact hrest h (by simp)
  refine zip_bytes _ (xor_below hb hh) _ g ?_ hg
  intro z hz
  rcases List.mem_append.mp hz with hz | hz
  · exact hrest z (List.mem_of_mem_tail hz)
  · simp at hz; omega

/-- One byte more: if the block so far is zero at the root, it stays so. -/
theorem divide_keeps_zero (root sum byte : Nat) (g rest : List Nat)
    (hr : root < 256) (hs : sum < 256) (hb : byte < 256) (hg : Bytes g) (hrest : Bytes rest)
    (hlen : rest.length = g.length) (hne : g ≠ []) (zero : value root 1 g = 0)
    (h : value root sum rest = 0) :
    value root (timesNat sum root ^^^ byte) (divide g rest byte) = 0 := by
  cases rest with
  | nil => simp at hlen; exact absurd (List.length_eq_zero_iff.mp hlen.symm) hne
  | cons first t =>
    have hfirst : first < 256 := hrest first (by simp)
    have ht : Bytes t := fun z hz => hrest z (by simp [hz])
    have hf := xor_below hb hfirst
    have hsr := below sum hs root hr
    have one : ∀ f < 256, timesNat 1 f = f := by decide +kernel
    have start : timesNat sum root ^^^ byte =
        (timesNat sum root ^^^ first) ^^^ timesNat 1 (byte ^^^ first) := by
      rw [one _ hf]
      calc timesNat sum root ^^^ byte
          = timesNat sum root ^^^ byte ^^^ (first ^^^ first) := by simp
        _ = _ := by ac_rfl
    have long : Bytes (t ++ [0]) := by
      intro z hz
      rcases List.mem_append.mp hz with hz | hz
      · exact ht z hz
      · simp at hz; omega
    simp only [divide, List.headD_cons, List.tail_cons]
    rw [start, value_sum root _ hr hf (t ++ [0]) g _ 1 (by simpa using hlen)
      (xor_below hsr hfirst) (by decide) long hg, zero, zero_times, value_append]
    have h' : value root (timesNat sum root ^^^ first) t = 0 := h
    simp [h', value, zero_times]

theorem whole_block (root : Nat) (g : List Nat) (hr : root < 256) (hg : Bytes g)
    (hne : g ≠ []) (zero : value root 1 g = 0) (data : List Nat) :
    ∀ (sum : Nat) (rest : List Nat), sum < 256 → Bytes data → Bytes rest →
      rest.length = g.length → value root sum rest = 0 →
      value root (value root sum data) (data.foldl (divide g) rest) = 0 := by
  induction data with
  | nil => intro sum rest _ _ _ _ h; exact h
  | cons byte data ih =>
    intro sum rest hs hd hrest hlen h
    have hb : byte < 256 := hd byte (by simp)
    exact ih _ _ (xor_below (below sum hs root hr) hb) (fun z hz => hd z (by simp [hz]))
      (divide_bytes g rest byte hg hrest hb) (divide_length g rest byte hlen hne)
      (divide_keeps_zero root sum byte g rest hr hs hb hg hrest hlen hne zero h)

theorem zeros_are_zero (root n : Nat) : value root 0 (List.replicate n 0) = 0 := by
  induction n with
  | zero => rfl
  | succ n ih => simpa [List.replicate_succ, value, zero_times] using ih

/-- Every generator has the length of its degree, holds bytes, and is zero at
the powers of 2 from 0 up to its degree. -/
theorem generators_have_their_roots : ∀ i < 26,
    (generators.getD i []).length = i + 5 ∧
    (∀ x ∈ generators.getD i [], x < 256) ∧
    ∀ k < i + 5, value (byteAt powers k) 1 (generators.getD i []) = 0 := by
  decide +kernel

theorem powers_below (k : Nat) : byteAt powers k < 256 := Nat.mod_lt _ (by decide)

/-- For every number of check words that a code uses, and all data: the block
with its check words is zero at every root of the generator. -/
theorem every_block_divides_evenly (i k : Nat) (hi : i < 26) (hk : k < i + 5)
    (data : List Nat) (hd : Bytes data) :
    value (byteAt powers k) 0 (data ++ remainder (generators.getD i []) data) = 0 := by
  obtain ⟨hlen, hg, roots⟩ := generators_have_their_roots i hi
  have hne : generators.getD i [] ≠ [] := by
    intro h
    rw [h] at hlen
    simp at hlen
  rw [value_append]
  exact whole_block _ _ (powers_below k) hg hne (roots k hk) data 0 _ (by decide) hd
    (by intro z hz; have := List.eq_of_mem_replicate hz; omega) (by simp)
    (zeros_are_zero _ _)

end Qrc
