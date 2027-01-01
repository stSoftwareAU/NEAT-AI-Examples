# OSS Scanner build image (https://github.com/anthropics/oss-scanner).
# The scanner builds this with the repository as the build context, then runs
# its audit offline, so every crate the examples and their tests need is
# fetched here. The base image matches the channel in rust-toolchain.toml.
FROM rust:1.99.0-trixie

# scanner contract: the checkout lives inside the image, at /src
COPY . /src
WORKDIR /src

# Full debug info and frame pointers.
ENV CARGO_PROFILE_DEV_DEBUG=true \
    CARGO_PROFILE_TEST_DEBUG=true \
    RUSTFLAGS="-C force-frame-pointers=yes"

# Install the pinned toolchain's components, fetch every crate against the
# lockfile, then build every example and every test.
RUN rustup toolchain install \
    && rustc --version \
    && cargo fetch --locked \
    && cargo build --locked --workspace --all-targets

# From here on the audit runs offline; keep cargo from reaching for the network.
ENV CARGO_NET_OFFLINE=true

# Smoke-run the checks on this repository; a failure warns rather than aborting
# the build. `quality.sh` runs everything.
RUN (timeout 900 cargo test --locked --package neat-ai-examples-checks \
      || echo "WARNING: smoke tests reported failures")
