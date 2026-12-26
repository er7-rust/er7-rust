# Multi-stage Containerfile for er7 (er7-cli) and er7-redact.
#
# Built with rootless Podman into FROM scratch OCI images containing only the
# statically linked musl binary, non-root passwd/group entries (65532:65532),
# and licence/third-party notices. No compiler, package manager, shell,
# debugger, CA bundle, or time zone data enters the runtime image.
#
# See spec/containerization-with-podman/images/index.md.

# Human-readable version: Fedora Minimal 43 (multi-arch: linux/amd64, linux/arm64)
# Checked: 2026-12-25 via registry.fedoraproject.org/v2/fedora-minimal/manifests/43
FROM registry.fedoraproject.org/fedora-minimal:43@sha256:f7e60e35e2156297f38da14e5a1129a0ccfc45df8b887b722314d50eb843de86 AS builder

ARG TARGETARCH

# Pinned build tool versions and SHA-256 digests (checked 2026-12-25).
# RUST_VERSION matches rust-toolchain.toml channel.
ENV RUST_VERSION=1.100.1 \
    RUST_SHA256_X86_64=cf0d1dc00dbccc0bc63ec0bdb3da8bafe3e969cb3fbfa36dc5e6205467a50fea \
    RUST_SHA256_AARCH64=480fe52727ce7372f0b2597c24e462bb3f25d1dc534a05c3e003cf7254e69153 \
    RUST_STD_MUSL_SHA256_X86_64=077a34ee391534782ff4b33e7d47f9517f694b92ae7c60e2a8526cce043da8ad \
    RUST_STD_MUSL_SHA256_AARCH64=af15016b12ee0e63c54c6142c4dd141a6cdbd98cba2ccecbc1e1ab22eadc7353 \
    CARGO_AUDITABLE_VERSION=v0.7.8 \
    CARGO_AUDITABLE_SHA256_X86_64=6de0005fc0d414551da45d679bca258565d521ff8ee51c9da10ceed6b957a033 \
    CARGO_AUDITABLE_SHA256_AARCH64=3a84e9242f1309e519e7eeb941e08c7857ca62ce663913c222a73481120461a5

COPY .container-cache /tmp/cache

RUN set -eu; \
    arch="${TARGETARCH:-$(uname -m)}"; \
    case "$arch" in \
        amd64|x86_64)  oci_arch=amd64; rust_arch=x86_64 ;; \
        arm64|aarch64) oci_arch=arm64; rust_arch=aarch64 ;; \
        *) echo "unsupported architecture: $arch" >&2; exit 1 ;; \
    esac; \
    if ls "/tmp/cache/rpms/${oci_arch}"/*.rpm >/dev/null 2>&1; then \
        rpm --import /etc/pki/rpm-gpg/RPM-GPG-KEY-43-fedora; \
        rpm --checksig "/tmp/cache/rpms/${oci_arch}"/*.rpm; \
        rpm -Uvh --replacepkgs "/tmp/cache/rpms/${oci_arch}"/*.rpm; \
        rm -rf /tmp/cache/rpms; \
    else \
        dnf5 install -y --setopt=install_weak_deps=False --setopt=tsflags=nodocs \
            gcc binutils python3 tar xz gzip; \
        dnf5 clean all; \
        rm -rf /var/cache/dnf /var/cache/libdnf5; \
    fi

RUN set -eu; \
    arch="${TARGETARCH:-$(uname -m)}"; \
    case "$arch" in \
        amd64|x86_64) \
            rust_arch=x86_64; \
            rust_sha="$RUST_SHA256_X86_64"; \
            std_sha="$RUST_STD_MUSL_SHA256_X86_64"; \
            aud_sha="$CARGO_AUDITABLE_SHA256_X86_64" ;; \
        arm64|aarch64) \
            rust_arch=aarch64; \
            rust_sha="$RUST_SHA256_AARCH64"; \
            std_sha="$RUST_STD_MUSL_SHA256_AARCH64"; \
            aud_sha="$CARGO_AUDITABLE_SHA256_AARCH64" ;; \
        *) echo "unsupported architecture: $arch" >&2; exit 1 ;; \
    esac; \
    fetch_verify() { \
        fname="$1"; url="$2"; expected="$3"; \
        if [ -f "/tmp/cache/tools/${fname}" ]; then \
            echo "${expected}  /tmp/cache/tools/${fname}" | sha256sum -c -; \
            mv "/tmp/cache/tools/${fname}" "/tmp/dl/${fname}"; \
        else \
            curl -fsSL --proto '=https' --tlsv1.3 -o "/tmp/dl/${fname}" "$url"; \
            echo "${expected}  /tmp/dl/${fname}" | sha256sum -c -; \
        fi; \
    }; \
    mkdir -p /tmp/dl /tmp/extract /usr/local; \
    rust_pkg="rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu.tar.xz"; \
    std_pkg="rust-std-${RUST_VERSION}-${rust_arch}-unknown-linux-musl.tar.xz"; \
    aud_pkg="cargo-auditable-${rust_arch}-unknown-linux-musl.tar.xz"; \
    fetch_verify "$rust_pkg" "https://static.rust-lang.org/dist/${rust_pkg}" "$rust_sha"; \
    fetch_verify "$std_pkg" "https://static.rust-lang.org/dist/${std_pkg}" "$std_sha"; \
    fetch_verify "$aud_pkg" "https://github.com/rust-secure-code/cargo-auditable/releases/download/${CARGO_AUDITABLE_VERSION}/${aud_pkg}" "$aud_sha"; \
    tar -xJf "/tmp/dl/${rust_pkg}" -C /tmp/extract \
        --wildcards \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/install.sh" \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/components" \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/rust-installer-version" \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/rustc/*" \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/cargo/*" \
        "rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/rust-std-${rust_arch}-unknown-linux-gnu/*"; \
    rm -f "/tmp/dl/${rust_pkg}"; \
    "/tmp/extract/rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu/install.sh" \
        --prefix=/usr/local --components=rustc,cargo,rust-std-${rust_arch}-unknown-linux-gnu --disable-ldconfig; \
    rm -rf "/tmp/extract/rust-${RUST_VERSION}-${rust_arch}-unknown-linux-gnu"; \
    tar -xJf "/tmp/dl/${std_pkg}" -C /tmp/extract; \
    rm -f "/tmp/dl/${std_pkg}"; \
    "/tmp/extract/rust-std-${RUST_VERSION}-${rust_arch}-unknown-linux-musl/install.sh" \
        --prefix=/usr/local --disable-ldconfig; \
    rm -rf "/tmp/extract/rust-std-${RUST_VERSION}-${rust_arch}-unknown-linux-musl"; \
    mkdir -p /tmp/extract/aud; \
    tar -xJf "/tmp/dl/${aud_pkg}" -C /tmp/extract/aud; \
    rm -f "/tmp/dl/${aud_pkg}"; \
    aud_bin="$(find /tmp/extract/aud -type f -name cargo-auditable | head -n 1)"; \
    [ -n "$aud_bin" ]; \
    install -m 0755 "$aud_bin" /usr/local/bin/cargo-auditable; \
    rm -rf /tmp/dl /tmp/extract /tmp/cache/tools; \
    rustc --version; \
    cargo --version; \
    cargo auditable --version

WORKDIR /src

COPY Cargo.toml Cargo.lock LICENSE.md rust-toolchain.toml ./
COPY bin/third-party-notices ./bin/third-party-notices
COPY er7 ./er7
COPY er7-core ./er7-core
COPY er7-redact ./er7-redact
COPY serde-er7 ./serde-er7
COPY er7-fake ./er7-fake
COPY er7-cli ./er7-cli
COPY er7-bench ./er7-bench
COPY er7-redact-bench ./er7-redact-bench

RUN set -eu; \
    arch="${TARGETARCH:-$(uname -m)}"; \
    case "$arch" in \
        amd64|x86_64)  rust_arch=x86_64 ;; \
        arm64|aarch64) rust_arch=aarch64 ;; \
        *) echo "unsupported architecture: $arch" >&2; exit 1 ;; \
    esac; \
    target="${rust_arch}-unknown-linux-musl"; \
    cargo_args="--release --locked"; \
    if [ -d /tmp/cache/vendor ] && [ -n "$(ls -A /tmp/cache/vendor 2>/dev/null)" ]; then \
        printf '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "/tmp/cache/vendor"\n' > /tmp/cargo-config.toml; \
        cargo_args="${cargo_args} --offline --config /tmp/cargo-config.toml"; \
    fi; \
    # shellcheck disable=SC2086
    cargo auditable build $cargo_args -p er7-cli -p er7-redact --target "$target"; \
    mkdir -p /out/licenses/er7 /out/licenses/er7-redact /out/rootfs/etc; \
    cp "target/${target}/release/er7" /out/er7; \
    cp "target/${target}/release/er7-redact" /out/er7-redact; \
    # Strip debug symbols only; --strip-all would remove .dep-v0 audit metadata.
    strip --strip-debug /out/er7 /out/er7-redact; \
    chmod 0555 /out/er7 /out/er7-redact; \
    for bin in /out/er7 /out/er7-redact; do \
        echo "=== Checking static linkage and audit metadata: ${bin} ==="; \
        if readelf -l "$bin" | grep -q 'INTERP'; then \
            echo "ERROR: ${bin} has a dynamic loader (INTERP)" >&2; exit 1; \
        fi; \
        if readelf -d "$bin" | grep -q '(NEEDED)'; then \
            echo "ERROR: ${bin} has dynamic library dependencies (NEEDED)" >&2; exit 1; \
        fi; \
        if ! readelf -S "$bin" | grep -q '\.dep-v0'; then \
            echo "ERROR: ${bin} is missing .dep-v0 cargo-auditable metadata" >&2; exit 1; \
        fi; \
    done; \
    /out/er7 --version; \
    /out/er7-redact --version; \
    cp er7-cli/LICENSE.md /out/licenses/er7/LICENSE.md; \
    cp er7-redact/LICENSE.md /out/licenses/er7-redact/LICENSE.md; \
    if [ -f /tmp/cargo-config.toml ]; then \
        CARGO_HOME=/tmp/cargo-empty; \
        mkdir -p "$CARGO_HOME"; \
        printf '[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = "/tmp/cache/vendor"\n' > "$CARGO_HOME/config.toml"; \
        CARGO_HOME="$CARGO_HOME" python3 bin/third-party-notices er7-cli > /out/licenses/er7/THIRD-PARTY-NOTICES.txt; \
        CARGO_HOME="$CARGO_HOME" python3 bin/third-party-notices er7-redact > /out/licenses/er7-redact/THIRD-PARTY-NOTICES.txt; \
    else \
        python3 bin/third-party-notices er7-cli > /out/licenses/er7/THIRD-PARTY-NOTICES.txt; \
        python3 bin/third-party-notices er7-redact > /out/licenses/er7-redact/THIRD-PARTY-NOTICES.txt; \
    fi; \
    chmod 0644 /out/licenses/er7/* /out/licenses/er7-redact/*; \
    printf 'er7:x:65532:65532:er7:/nonexistent:/sbin/nologin\n' > /out/rootfs/etc/passwd; \
    printf 'er7:x:65532:\n' > /out/rootfs/etc/group; \
    chmod 0644 /out/rootfs/etc/passwd /out/rootfs/etc/group; \
    rm -rf /tmp/cache /tmp/cargo-config.toml /tmp/cargo-empty /src/target /usr/local/lib/rustlib /usr/local/bin/rustc /usr/local/bin/cargo /usr/local/bin/cargo-auditable

FROM scratch AS binaries
COPY --from=builder /out/er7 /er7
COPY --from=builder /out/er7-redact /er7-redact

FROM scratch AS er7-redact
COPY --from=builder /out/rootfs/etc/passwd /etc/passwd
COPY --from=builder /out/rootfs/etc/group /etc/group
COPY --from=builder /out/licenses/er7-redact/ /usr/share/licenses/er7-redact/
COPY --from=builder /out/er7-redact /usr/bin/er7-redact
LABEL org.opencontainers.image.title="er7-redact" \
      org.opencontainers.image.description="Redact patient detail from HL7® v2 messages in the ER7 encoding. HL7®, and FHIR® are the registered trademarks of Health Level Seven International and their use of these trademarks does not constitute an endorsement by HL7." \
      org.opencontainers.image.url="https://er7-rust.github.io/er7-redact/" \
      org.opencontainers.image.source="https://github.com/er7-rust/er7-rust" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0"
USER 65532:65532
ENTRYPOINT ["/usr/bin/er7-redact"]

FROM scratch AS er7
COPY --from=builder /out/rootfs/etc/passwd /etc/passwd
COPY --from=builder /out/rootfs/etc/group /etc/group
COPY --from=builder /out/licenses/er7/ /usr/share/licenses/er7/
COPY --from=builder /out/er7 /usr/bin/er7
LABEL org.opencontainers.image.title="er7" \
      org.opencontainers.image.description="Read, query, normalize, and fake HL7® v2 messages in the ER7 encoding. HL7®, and FHIR® are the registered trademarks of Health Level Seven International and their use of these trademarks does not constitute an endorsement by HL7." \
      org.opencontainers.image.url="https://er7-rust.github.io/" \
      org.opencontainers.image.source="https://github.com/er7-rust/er7-rust" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0"
USER 65532:65532
ENTRYPOINT ["/usr/bin/er7"]
