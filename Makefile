# SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT

# make check     everything that must pass before a push; CI runs the same
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      build the fuzz targets and run each for a minute (nightly)
# make coverage  every line, function and region is reached by a test
# make bench     how long each step takes
# make proofs    what is proved about the encoder, checked by Lean
# make anneal    what is proved about the Rust code itself, checked by Anneal
# make licences  every file names its licence (reuse)

.PHONY: check fmt lint test doc deny complexity dependencies names seeds fuzz coverage bench proofs anneal licences

check: fmt lint test doc deny complexity dependencies names

fmt:
	cargo fmt --all -- --check
	cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

test: seeds
	cargo test --workspace --all-features --locked

doc:
	RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features --locked

deny:
	cargo deny --locked check

complexity:
	python3 -I scripts/complexity_check.py

names:
	python3 -I scripts/check_names.py
	python3 -I scripts/check_unsafe.py

dependencies:
	python3 -I scripts/dependency_check.py

seeds:
	bash scripts/check_seeds.sh

fuzz:
	@for target in draw encode; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=60 -max_len=4000 || exit 1; \
	done

coverage:
	cargo llvm-cov --all-features \
	  --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	RUSTFLAGS='--cfg fuzzing' cargo bench --target-dir target/bench

proofs:
	! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	cd proofs && lake build

# Anneal reads what the compiler makes of the source file named in the request
# and checks the proof against that: about two minutes.
anneal:
	cargo anneal verify --request proofs/anneal/step.json

licences:
	reuse lint --quiet
