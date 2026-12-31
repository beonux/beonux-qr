# SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# ClusterFuzzLite build image. The build context is the
# repository root; build.sh builds every cargo-fuzz target.
FROM gcr.io/oss-fuzz-base/base-builder-rust:v1@sha256:d1be371c4cfc63cb13da67c661c551f84817db1e0dca6508818edd180843de60
COPY . $SRC/qrc
WORKDIR $SRC/qrc
COPY .clusterfuzzlite/build.sh $SRC/
