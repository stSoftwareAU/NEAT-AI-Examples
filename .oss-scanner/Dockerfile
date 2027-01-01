# OSS Scanner build image (https://github.com/anthropics/oss-scanner).
# The scanner builds this with the repository as the build context, then runs
# its audit offline, so every dependency the repository's checks need is
# fetched here. CI uses Deno v2.x; the image pins the current 2.9 release.
FROM denoland/deno:debian-2.9.7

ENV DEBIAN_FRONTEND=noninteractive
# bash and git are spawned by some tests; shellcheck is for the scanner.
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates bash git shellcheck \
    && rm -rf /var/lib/apt/lists/*

# scanner contract: the checkout lives inside the image, at /src
COPY . /src
WORKDIR /src

# Fetch every jsr: module against the lockfile and type-check all sources and
# tests (CI runs `deno check -- **/*.ts`).
RUN deno install --frozen --lock=deno.lock \
    && deno check .

# Smoke-run a small slice of the unit tests; a failure warns rather than
# aborting the build. The full suite is in quality.sh ("Unit Tests").
RUN (deno test --frozen --no-check -A --reporter=dot \
      common/lockfile_test.ts \
      || echo "WARNING: smoke tests reported failures")
