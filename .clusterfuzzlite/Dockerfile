# The image ClusterFuzzLite builds the fuzz targets in (fuzz/). Pinned by
# digest; dependabot keeps it current.
FROM gcr.io/oss-fuzz-base/base-builder-rust@sha256:51f55e3806c7f4d44e012d9bf054662428f58e68cfbf83c8d819cdef57fe08bd

# The image's own nightly predates the crate's rust-version.
ENV RUSTUP_TOOLCHAIN=nightly-2026-10-11
RUN rustup toolchain install nightly-2026-10-11 --profile minimal --component rust-src

COPY . $SRC/chanto
WORKDIR $SRC/chanto
COPY .clusterfuzzlite/build.sh $SRC/
