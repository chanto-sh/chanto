# The image ClusterFuzzLite builds the fuzz targets in (fuzz/). Pinned by
# digest; dependabot keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:728df31ce4865904cf5a222e2744af838873cf4bb5f30d6931a5614788d25261

# The image's own nightly predates the crate's rust-version.
ENV RUSTUP_TOOLCHAIN=nightly-2026-10-11
RUN rustup toolchain install nightly-2026-10-11 --profile minimal --component rust-src

COPY . $SRC/chanto
WORKDIR $SRC/chanto
COPY .clusterfuzzlite/build.sh $SRC/
