# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-qr
Version:        0.0.10
Release:        1%{?dist}
Summary:        Write a text as a QR code: PNG, SVG, PDF, EPS or on the terminal
License:        MIT OR Apache-2.0
URL:            https://github.com/beonux/beonux-qr
Source0:        %{url}/releases/download/v%{version}/qrc-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/qrc-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.85
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3

%description
The program qrc reads a text from standard input and writes its QR code as a
PNG, as an SVG or on the terminal. The text never stands in the command line,
where other programs could read it.

%prep
%setup -q -n qrc-%{version}
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make build PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/qrc
%{_datadir}/bash-completion/completions/qrc
%{_datadir}/fish/vendor_completions.d/qrc.fish
%{_mandir}/man1/qrc.1*
%{_datadir}/zsh/site-functions/_qrc

%changelog
* Fri Jan 01 2027 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.10-1
- QRC 0.0.10: logos, PDF and EPS, Micro QR, SEPA payments.

* Fri Jan 01 2027 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.9-1
- First package.
