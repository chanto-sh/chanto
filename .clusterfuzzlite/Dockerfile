# The image ClusterFuzzLite builds the fuzz targets in (fuzz/). Pinned by
# digest; dependabot keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:6f8e76ed447d22b110c981db608e20d9cd4d3a805d4276f356d28f8462314164

# The image's own nightly predates the crate's rust-version.
ENV RUSTUP_TOOLCHAIN=nightly-2026-10-11
RUN rustup toolchain install nightly-2026-10-11 --profile minimal --component rust-src

COPY . $SRC/chanto
WORKDIR $SRC/chanto
COPY .clusterfuzzlite/build.sh $SRC/
