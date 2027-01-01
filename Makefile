# SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT

# make check     everything that must pass before a push; CI runs the same
# make seeds     every kept input once through its fuzz target, with normal Rust
# make install   put the program, its manual page and the licences under DESTDIR
# make generated writes the completions and the manual page's options again
# make fuzz      build the fuzz targets and run each for a minute (nightly)
# make examples  every example is started, and every public function has one
# make readers   codes of every kind, read by a reader that is not ours
# make coverage  every line, function and region is reached by a test
# make bench     how long each step takes and the most memory, each with a limit
# make wasm      the library as a module for browsers
# make proofs    what is proved about the encoder, checked by Lean
# make anneal    what is proved about the Rust code itself, checked by Anneal
# make markdown  the form of every page, by markdownlint. Needs npm
# make licences  every file names its licence (reuse)

.PHONY: uninstall check build install verify-install fmt lint test doc deny complexity dependencies names seeds fuzz coverage bench wasm proofs anneal licences demo api generated readers examples markdown

PREFIX ?= /usr/local
DESTDIR ?=

check: fmt lint test doc deny complexity dependencies names

build:
	cargo build --release --locked

# The folders come first: the `install` of macOS cannot make them on the way.
install: build
	install -d "$(DESTDIR)$(PREFIX)/bin" \
		"$(DESTDIR)$(PREFIX)/share/man/man1" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-qr" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions"
	install -m 0755 target/release/qrc "$(DESTDIR)$(PREFIX)/bin/qrc"
	install -m 0644 man/qrc.1 "$(DESTDIR)$(PREFIX)/share/man/man1/qrc.1"
	install -m 0644 LICENSES/MIT.txt LICENSES/Apache-2.0.txt "$(DESTDIR)$(PREFIX)/share/licenses/beonux-qr"
	install -m 0644 completions/qrc.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/qrc"
	install -m 0644 completions/qrc.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/qrc.fish"
	install -m 0644 completions/_qrc "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_qrc"

uninstall:
	rm -f "$(DESTDIR)$(PREFIX)/bin/qrc" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/qrc" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/qrc.fish" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/qrc.1" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_qrc"
	rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-qr/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-qr/Apache-2.0.txt"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-qr" 2>/dev/null || true

verify-install:
	rm -rf target/stage
	$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	python3 -I scripts/check_install.py target/stage
	python3 -I scripts/check_manual.py man/qrc.1 target/stage/usr/bin/qrc
	python3 -I scripts/check_completions.py target/stage/usr/bin/qrc
	@touch target/stage/usr/share/licenses/beonux-qr/of-somebody-else
	$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@rm target/stage/usr/share/licenses/beonux-qr/of-somebody-else # it stayed, or this fails
	$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-qr

generated:
	cargo build --quiet
	target/debug/qrc --print bash > completions/qrc.bash
	target/debug/qrc --print zsh > completions/_qrc
	target/debug/qrc --print fish > completions/qrc.fish
	target/debug/qrc --print powershell > completions/qrc.ps1
	target/debug/qrc --print manual > man/qrc.1

fmt:
	cargo fmt --all -- --check
	cargo fmt --manifest-path fuzz/Cargo.toml -- --check
	cargo fmt --manifest-path readers/Cargo.toml -- --check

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
	python3 -I scripts/check_links.py
	python3 -I scripts/check_spelling.py
	python3 -I scripts/check_form.py
	python3 -I scripts/check_plan.py
	python3 -I scripts/check_examples.py
	python3 -B -m unittest discover -q -s tests
	python3 -I scripts/check_versions.py --readme ""

dependencies:
	python3 -I scripts/dependency_check.py

seeds:
	bash scripts/check_seeds.sh

fuzz:
	@for target in account draw encode logo payment; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=60 -max_len=4000 || exit 1; \
	done

examples:
	python3 -I scripts/check_examples.py --run

readers:
	cargo run --quiet --release --locked --manifest-path readers/Cargo.toml

coverage:
	cargo llvm-cov --all-features \
	  --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	RUSTFLAGS='--cfg fuzzing' cargo bench --bench qrc --target-dir target/bench
	cargo build --release --locked
	python3 -I scripts/check_memory.py target/release/qrc

wasm:
	cargo rustc --lib --release --locked --features wasm --crate-type cdylib \
		--target wasm32-unknown-unknown --target-dir target/wasm

proofs:
	! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	cd proofs && lake build

# Anneal reads what the compiler makes of the source file named in the request
# and checks the proof against that: about two minutes.
anneal:
	cargo anneal verify --request proofs/anneal/step.json

# Compares the interface with the release on crates.io. Needs the network.
api:
	python3 -I scripts/check_api.py

# Records the demo of the README. Needs vhs, ttyd and ffmpeg.
demo: build
	vhs .github/demo.tape

markdown:
	npm ci --prefix .github/markdownlint --ignore-scripts --no-audit --no-fund --silent
	.github/markdownlint/node_modules/.bin/markdownlint-cli2

licences:
	reuse lint --quiet
