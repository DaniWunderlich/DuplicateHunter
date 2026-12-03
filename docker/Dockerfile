FROM node:26.13.0-bookworm-slim@sha256:add5c17c14752c54d2f3d519ec46a3815684d41c33f198bcb09fb998f7dcbf68 AS node
FROM rust:1.100.0-slim-bookworm@sha256:7c7d4eb4d05b7781187a327809466cfddf29753f6defdc3d19a0e291951b7a37 AS tools

# Download/install tools only at image build time. Test runs have no network.
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config ca-certificates curl file git sqlite3 python3 \
    libwebkit2gtk-4.1-dev libxdo-dev libssl-dev \
    libayatana-appindicator3-dev librsvg2-dev \
    xvfb xauth webkit2gtk-driver xclip wl-clipboard xdg-utils \
    && rm -rf /var/lib/apt/lists/*

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

COPY rust-toolchain.toml /opt/sandbox/rust-toolchain.toml
RUN rustup component add rustfmt clippy rust-analyzer --toolchain 1.100.0 \
    && useradd --uid 10001 --create-home sandbox

# Entirely synthetic data, created inside the image, never copied from the host.
RUN mkdir -p /opt/fixtures/nested \
    && printf 'duplicate hunter sample\n' > /opt/fixtures/original.txt \
    && cp /opt/fixtures/original.txt /opt/fixtures/nested/renamed.txt \
    && printf 'different hunter sample\n' > /opt/fixtures/different.txt \
    && touch /opt/fixtures/empty-a /opt/fixtures/empty-b \
    && ln /opt/fixtures/original.txt /opt/fixtures/hardlink.txt \
    && ln -s original.txt /opt/fixtures/symlink.txt \
    && printf 'unreadable fixture\n' > /opt/fixtures/unreadable.txt \
    && chmod 000 /opt/fixtures/unreadable.txt \
    && find /opt/fixtures -type d -exec chmod 555 {} +

COPY docker/check.sh /opt/sandbox/check.sh
USER 10001:10001
WORKDIR /workspace
CMD ["bash", "/opt/sandbox/check.sh"]

FROM tools AS sources
USER root
WORKDIR /opt/project
COPY Cargo.toml rust-toolchain.toml ./
COPY crates/ ./crates/
COPY apps/terminal/ ./apps/terminal/
COPY apps/desktop/ ./apps/desktop/
COPY scripts/compare-platform-evidence.py ./scripts/compare-platform-evidence.py

# Used only when deliberately updating the checked-in dependency lockfile.
FROM sources AS dependency-lock
RUN cargo generate-lockfile

FROM sources AS dev
COPY Cargo.lock ./
RUN cargo fetch --locked \
    && CARGO_TARGET_DIR=/opt/build cargo build --offline --locked \
    && cp /opt/build/debug/dphunt /usr/local/bin/dphunt
COPY docker/run-tests.sh /opt/sandbox/run-tests.sh
COPY docker/demo.sh /opt/sandbox/demo.sh
COPY docker/analysis-demo.sh /opt/sandbox/analysis-demo.sh
COPY docker/tui-pty-test.py /opt/sandbox/tui-pty-test.py
COPY docker/tui-demo.sh /opt/sandbox/tui-demo.sh
USER 10001:10001
WORKDIR /workspace

# Browser and native desktop tooling are isolated from the smaller CLI/TUI image.
FROM dev AS desktop-dependencies
USER root
WORKDIR /opt/project/apps/desktop
RUN npm ci --ignore-scripts --no-audit --no-fund
ENV PLAYWRIGHT_BROWSERS_PATH=/opt/playwright
RUN npx playwright install --with-deps chromium \
    && cargo install tauri-driver --version 2.1.0 --locked

FROM desktop-dependencies AS desktop
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
COPY docker/collect-rust-tests.py /opt/sandbox/
RUN npm run lint && npm run build \
    && ! grep -R '__test__/invoke' dist/
WORKDIR /opt/project
ENV CARGO_TARGET_DIR=/opt/gui-target CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0
RUN cargo fmt --all --check \
    && cargo build --offline --locked -p duplicate-hunter-desktop --features test-harness \
    && cargo test --workspace --offline --locked --no-run --message-format=json | python3 /opt/sandbox/collect-rust-tests.py
RUN cp /opt/gui-target/debug/dphunt /usr/local/bin/dphunt
RUN cargo clippy --workspace --all-targets --all-features --offline --locked -- -D warnings
COPY ci/ /opt/project/ci/
COPY docker/desktop-tests.sh docker/desktop-fixtures.py docker/desktop-native-test.py /opt/sandbox/
USER 10001:10001
WORKDIR /workspace
CMD ["bash", "/opt/sandbox/desktop-tests.sh"]

# Explicit native application variant. Standard test binaries keep their guard.
FROM desktop AS native-preview
USER root
WORKDIR /opt/project
RUN cargo build --offline --locked -p dphunt -p duplicate-hunter-desktop \
    --features dphunt/native-app,duplicate-hunter-desktop/native-app \
    && mkdir -p /opt/native-preview/bin \
    && cp /opt/gui-target/debug/dphunt /opt/gui-target/debug/duplicate-hunter-desktop /opt/native-preview/bin/
COPY docker/native-tests.sh /opt/sandbox/
USER 10001:10001
WORKDIR /workspace
CMD ["bash", "/opt/sandbox/native-tests.sh"]

# Compile/lint Windows branches on Linux; this never executes a Windows binary
# and is explicitly not a substitute for the hosted Windows job.
FROM desktop AS windows-cross-check
USER root
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-pc-windows-gnu --toolchain 1.100.0
RUN cargo clippy --manifest-path /opt/project/Cargo.toml --target x86_64-pc-windows-gnu --offline --locked --tests \
    -p dh-core -p dh-app -p dh-data -p dh-treemap -p dh-runtime -p dphunt --features dphunt/hosted-windows-tests -- -D warnings \
    && cargo clippy --manifest-path /opt/project/Cargo.toml --target x86_64-pc-windows-gnu --offline --locked --tests \
    -p dh-runtime -p dphunt --features dphunt/native-app -- -D warnings
USER 10001:10001
