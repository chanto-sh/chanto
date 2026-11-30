# The image ClusterFuzzLite builds the fuzz targets in (fuzz/). Pinned by
# digest; dependabot keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:99ce521d18330119973205ac941a46f3aa5a1b13eb41d193127d1a1321e95c84

# The image's own nightly predates the crate's rust-version.
ENV RUSTUP_TOOLCHAIN=nightly-2026-10-11
RUN rustup toolchain install nightly-2026-10-11 --profile minimal --component rust-src

COPY . $SRC/chanto
WORKDIR $SRC/chanto
COPY .clusterfuzzlite/build.sh $SRC/
