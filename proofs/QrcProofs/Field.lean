-- SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
-- SPDX-License-Identifier: Apache-2.0 OR MIT

/-!
The field of 256 elements of the error correction (`src/code/ecc.rs`).

`times` goes through tables of powers and logarithms, as the Rust function
does. `slow` is the definition: multiply without carries and take the rest
after division by 0x11D. They agree on all 65,536 pairs, and `times` obeys the
laws of a field that the proof about the error correction needs.
-/

namespace Qrc

/-- A table of bytes in one number, the first byte lowest. -/
def byteAt (table i : Nat) : Nat := (table >>> (8 * i)) % 256

/-- `FIELD.0`: the powers of 2, twice over. A test in Rust compares them. -/
def powers : Nat := 0x8e47add86c361b83cfe9fa7db0582c160b8bcbebfbf3f7f5f47a3d90482412098a45ac562b9bc3eff9f279b259a251a653a7dde070381c0e078dc86432198241ae57a5dc6e3795c46231964babdbe3fff1f67bb3d7e5fc7e3f91c663bfd1e673b7d5e472399249aa55a452299a4da8542a158442219e4fa9da6db85c2e1785cc663397c5ec763b93c7edf87c3e1f81ce67bdd068341a0d884422118643afd9e271b65ba3dfe1fe7fb1d66bbbd3e7fdf0783c1e0f89ca65bc5e2f99c261be5fa1de6fb9d269ba5da05028140a058c46239fc1ee77b5d46a35944a259c4e279dc06030180c06038fc9ea75b45a2d984c261387cde8743a1d80402010080402018e47add86c361b83cfe9fa7db0582c160b8bcbebfbf3f7f5f47a3d90482412098a45ac562b9bc3eff9f279b259a251a653a7dde070381c0e078dc86432198241ae57a5dc6e3795c46231964babdbe3fff1f67bb3d7e5fc7e3f91c663bfd1e673b7d5e472399249aa55a452299a4da8542a158442219e4fa9da6db85c2e1785cc663397c5ec763b93c7edf87c3e1f81ce67bdd068341a0d884422118643afd9e271b65ba3dfe1fe7fb1d66bbbd3e7fdf0783c1e0f89ca65bc5e2f99c261be5fa1de6fb9d269ba5da05028140a058c46239fc1ee77b5d46a35944a259c4e279dc06030180c06038fc9ea75b45a2d984c261387cde8743a1d8040201008040201

/-- `FIELD.1`: the logarithms. -/
def logs : Nat := 0xaf5850a8eaf4d674e8ade7e6e9d5ae4fd72c757aeb16f50b51a0a99cb05f59cb5a3eccbbb18660fbaa559d29523ba16cf66f0c7fec4917c476a47bb7d8432d1fa2416d4753393c849e5d2a14abd356f261befcdcb2978790cdcfbc955bd13f372e892023d99244117cb4b8267799a5e318fec531edde4a670d63808cf7c0700757a7f373ace5d44e2b79150a9f9b5eca3dba85fa54283a6b6e7e48c3a3b6421e404638835c13d2f1bddb968fce94d03688229110b32598e2fd30dd66628bbf06a672e44d78099ac9b9f9276a7dc2b51d458212f0da8e9335210f24e12f658a05714c08c8f869c11c81ef8d340ee064044bc7681bee33df03c61a320219010000

def timesNat (a b : Nat) : Nat :=
  if a = 0 ∨ b = 0 then 0 else byteAt powers (byteAt logs a + byteAt logs b)

/-- Twice the value, without carries, below 256 again. -/
def double (value : Nat) : Nat := (value <<< 1) ^^^ ((value >>> 7) * 0x11D)

/-- Multiplication by its definition, from the highest bit of `b` down. -/
def slow (a b : Nat) : Nat :=
  let add := fun (i sum : Nat) => double sum ^^^ (b >>> i % 2) * a
  add 0 (add 1 (add 2 (add 3 (add 4 (add 5 (add 6 (add 7 0)))))))

theorem times_is_multiplication :
    ∀ a < 256, ∀ b < 256, timesNat a b = slow a b := by decide +kernel

end Qrc
