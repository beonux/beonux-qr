#!/bin/bash -eu
# SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# ClusterFuzzLite build: every fuzz target, its stored inputs beside it.
cd "$SRC/qrc"
cargo fuzz build -O
for target in $(cargo fuzz list); do
  cp "fuzz/target/x86_64-unknown-linux-gnu/release/$target" "$OUT/"
  zip -q -j -r "$OUT/${target}_seed_corpus.zip" "fuzz/corpus/$target"
done
