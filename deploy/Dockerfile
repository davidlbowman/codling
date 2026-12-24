# Everything needed to work on Codling. Releases are not built from this.
FROM rust:1.99.1-slim-trixie
RUN apt-get update -q \
    && apt-get install -qy --no-install-recommends gcc git libc6-dev make python3 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add clippy rustfmt \
    # The repo belongs to someone outside the container.
    && git config --system safe.directory '*' \
    # Anyone may write here, because it runs as whoever starts it.
    && mkdir -m 1777 /cache /cache/cargo /cache/target /cache/repos
ENV CARGO_HOME=/cache/cargo CARGO_TARGET_DIR=/cache/target HOME=/tmp
WORKDIR /work
