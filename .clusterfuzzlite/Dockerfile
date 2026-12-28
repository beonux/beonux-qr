# SPDX-FileCopyrightText: 2022-2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# ClusterFuzzLite build image. The build context is the
# repository root; build.sh builds every cargo-fuzz target.
FROM gcr.io/oss-fuzz-base/base-builder-rust:v1@sha256:99ce521d18330119973205ac941a46f3aa5a1b13eb41d193127d1a1321e95c84
COPY . $SRC/qrc
WORKDIR $SRC/qrc
COPY .clusterfuzzlite/build.sh $SRC/
