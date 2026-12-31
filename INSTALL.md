# Install

Three ways in, depending on what you are doing. If you only want to look at
a message and get on with your day, start with the command line — it needs
no Rust knowledge at all.

- [The command line](#the-command-line)
- [As a library](#as-a-library)
- [From source](#from-source)
- [Requirements](#requirements)
- [Verifying the install](#verifying-the-install)
- [Uninstalling](#uninstalling)

Full documentation is at <https://er7-rust.github.io>; the [install page](https://er7-rust.github.io/install/)
there covers the same ground with more examples.

## The command line

Two binaries ship in this workspace. Each is a single self-contained
executable with no runtime to install alongside it — no JVM, no
interpreter, no service.

| You have | Install `er7` with |
| -------- | ------------------ |
| macOS or Linux | [`brew install er7-rust/tap/er7`](#homebrew-macos-and-linux) |
| Windows | [`winget install er7`](#winget-windows), [`choco install er7`](#chocolatey-windows), or [`scoop install er7-rust/er7`](#scoop-windows), not available yet |
| Debian or Ubuntu | [`sudo apt install er7`](#apt-debian-and-ubuntu), after adding this project's signed repository |
| Podman (Linux or macOS) | [`bin/container-build`](#podman-oci-containers), built from a checkout; no public registry yet |
| `cargo-dist` (shell, PowerShell, `cargo-binstall`) | [`cargo-dist`](#cargo-dist-shell-powershell-and-cargo-binstall), built from a checkout today; hosted installers start on the next tagged release |
| Rust, on any platform | [`cargo install er7-cli`](#cargo-any-platform) |

`er7-redact` installs with [`apt`](#apt-debian-and-ubuntu) on Debian or
Ubuntu, with cargo on any platform, or runs in a local Podman container built
from a checkout.

### Homebrew (macOS and Linux)

```sh
brew install er7-rust/tap/er7
```

This installs a prebuilt `er7` for arm64 or x86-64, so it needs no Rust. The
full name `er7-rust/tap/er7` adds this project's
[tap](https://github.com/er7-rust/homebrew-tap); plain `brew install er7` does
not work on a machine without it. Update with `brew upgrade er7`. The details
are in [`spec/homebrew/`](spec/homebrew/index.md).

The formula still installs `er7` 0.2.2, one release behind, which has no
`--max-outline-bytes` option. Use [cargo](#cargo-any-platform) for 0.3.0.

### winget (Windows)

**Not available yet.** The package is submitted and
[awaiting Microsoft's review](https://github.com/microsoft/winget-pkgs/pull/515470).
Until it is published, use cargo. After that:

```powershell
winget install er7
```

This will install a prebuilt `er7.exe` for x64 or arm64, with no Rust and no
administrator rights needed. Update with `winget upgrade er7`. If winget ever
finds a second package of that name, use `winget install --id er7-rust.er7`. The
details are in [`spec/winget/`](spec/winget/index.md).

### Chocolatey (Windows)

**Not available yet.** The Chocolatey package generator and Windows CI test are
ready; submission to the Chocolatey Community Repository awaits a maintainer
release push and moderator review. Until it is published, use cargo. After that:

```powershell
choco install er7
```

This will install the prebuilt portable `er7.exe` for x64 or arm64 with no Rust
and no Visual C++ redistributable needed. Update with `choco upgrade er7`. The
details are in [`spec/chocolatey/`](spec/chocolatey/index.md).

### Scoop (Windows)

**Not available yet.** The Scoop manifest generator and Windows CI test are
ready; publishing awaits creating the `er7-rust/scoop-bucket` repository and
committing `bucket/er7.json`. Until it is published, use cargo. After that:

```powershell
scoop bucket add er7-rust https://github.com/er7-rust/scoop-bucket
scoop install er7-rust/er7
```

This will install the prebuilt `er7.exe` for x64 or arm64 with no Rust, no
Visual C++ redistributable, and no administrator rights needed. Update with
`scoop update er7`. The details are in [`spec/scoop/`](spec/scoop/index.md).

### cargo (any platform)

```sh
cargo install er7-cli       # installs `er7`
cargo install er7-redact    # installs `er7-redact`
```

The `er7` command comes from `er7-cli`. `cargo install er7` no longer installs
a command: `er7` is a library.

`cargo install` puts them in `~/.cargo/bin`, which Rust's installer adds to
your `PATH`.

### apt (Debian and Ubuntu)

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://er7-rust.github.io/apt/er7.asc |
    sudo tee /etc/apt/keyrings/er7.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/er7.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/er7.sources >/dev/null
Types: deb
URIs: https://er7-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/er7.asc
SOURCES

sudo apt update
sudo apt install er7
sudo apt install er7-redact   # optional
```

This installs prebuilt `er7` and `er7-redact` packages for `amd64` or
`arm64` from the flat DEB822 repository signed with OpenPGP Ed25519 key
`82BF111F447042D14B08AF68D2724C1A0E3153FD` (no Rust toolchain needed).
Confirm the downloaded key fingerprint with
`gpg --show-keys /etc/apt/keyrings/er7.asc`. Update with
`sudo apt update && sudo apt install --only-upgrade er7 er7-redact`. The
details are in [`spec/apt/`](spec/apt/index.md).

### cargo-dist (shell, PowerShell, and cargo-binstall)

`dist-workspace.toml` configures [`cargo-dist`](spec/cargo-dist/index.md)
(`0.33.1`) for both `er7-cli` (`er7`) and `er7-redact` (`er7-redact`) across
eight targets (macOS, Linux gnu and musl, and static-CRT Windows, on arm64 and
x86-64). Because `er7-cli` `0.3.0` and `er7-redact` `0.10.2` were tagged
before `dist-workspace.toml` landed, hosted `<crate>-installer.sh`,
`<crate>-installer.ps1`, and `dist-manifest.json` (`cargo-binstall`) assets
ship starting with the next tagged release of each crate. From a checkout
today:

```sh
cargo dist plan --tag=er7-cli-v0.3.0
cargo dist build --tag=er7-cli-v0.3.0
```

### Podman (OCI containers)

No public container registry image is published yet. Rootless Podman
`FROM scratch` static images for `er7` and `er7-redact` (non-root
`65532:65532`, no shell, no network) can be built and verified from a
checkout ([`spec/containerization-with-podman/images/`](spec/containerization-with-podman/images/index.md)):

```sh
bin/container-build
bin/container-test
podman run --rm --user 65532:65532 --read-only --read-only-tmpfs=false \
  --cap-drop=ALL --security-opt=no-new-privileges --network=none \
  --memory=64m --memory-swap=64m --cpus=1 --pids-limit=16 \
  localhost/er7:0.3.0 fake --seed 1 oru-r01
```

### Using the commands

The CLI integration suites verify Unicode filenames, UTF-8 pipes, and
exact CR, LF, and CRLF output on Linux and Windows. They also verify that
invalid UTF-8 leaves an existing output file intact. See the
[verification record](tasks.md#production-readiness-review-2026-11-19).

```sh
er7 message.er7                        # every value, with the path that names it
er7 --query PID-5.1 message.er7        # read one value
er7 --query OBX-5 message.er7          # every match, one per line
er7 --raw --query OBX-5 message.er7    # text as sent, escapes not decoded
er7 --normalize --terminator lf m.er7  # rewrite as canonical ER7
er7 --message 2 batch.er7              # the second message of a batch

er7-redact message.er7                 # redact with the built-in policy
er7-redact --report message.er7        # say what would change, change nothing
er7-redact --show-policy               # the built-in policy, as an editable file
er7-redact -p my.policy message.er7    # apply your own policy file
er7-redact -r "NTE-3 clear" m.er7      # or one rule, inline
```

Every label in `er7`'s default outline is itself a valid query, so you can
read a path off the output and paste it straight back in.

Reading is from a named file or standard input, writing to standard output
or a named file with `-o`. `er7 --help` and `er7-redact --help` list the
rest; the full contracts are
[`er7-cli/spec/index.md`](er7-cli/spec/index.md)
and
[`er7-redact/spec/10-command-line-interface/index.md`](er7-redact/spec/10-command-line-interface/index.md).

**Before piping patient data anywhere**, read
[§1.4 of the family policy](spec/01-family-policy/index.md). `er7-redact
--report` prints paths and actions and *no values*, which is the form that
can safely go into a ticket.

## As a library

Take the layer you want, and skip what you do not:

```sh
cargo add er7           # parse, query, edit, write. No third-party code.
cargo add er7 --features full  # also redaction, Serde, fake data, the CLI
cargo add er7-redact    # redaction on its own
cargo add serde-er7     # Serde support on its own
```

```rust
let message = er7::parse(text)?;

assert_eq!(message.query("PID-5.1")?.as_deref(), Some("EVERYWOMAN"));
assert_eq!(message.to_er7(), text);   // byte for byte
```

With no features, `er7` pulls in only `er7-core`, which depends on nothing,
which matters where dependency trees get audited. Each feature adds one
module: `redact`, `serde`, `fake`, and `cli`; `full` adds all four.

**For redaction, use `er7` 0.8 or later.** The `redact` and `full` features of
earlier versions use an older `er7-redact`, which can skip rules without an
error: those after a lone carriage return in a policy file and, before 0.7, a
mistyped line such as `pid-5 clear`.

## From source

```sh
git clone https://github.com/er7-rust/er7-rust.git
cd er7-rust
cargo build --workspace
cargo test --workspace
```

One `Cargo.lock` at the workspace root covers every member; a crate does
not carry its own. Use `-p <crate>` to scope a command to one member:

```sh
cargo test -p er7-redact
cargo run -p er7-cli -- --query PID-5.1 er7-core/samples/oru_r01.er7
cargo bench -p er7-bench
```

The four checks that define "done" for any change:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --check
for c in er7 er7-core er7-redact serde-er7 er7-cli er7-fake; do
    cargo rustdoc --lib -p "$c" -- -D warnings -D missing-docs
done
```

Mirrors of the repository are on
[GitLab](https://gitlab.com/er7-rust) and
[Codefloe](https://codefloe.com/er7-rust); issues live on GitHub.

## Requirements

| | |
|---|---|
| Rust | Current stable minus two releases. Today that is **1.99**. |
| Edition | 2024, which needs 1.85 — no longer the binding constraint. |
| Platform | Anything Rust targets. No platform-specific code, no C dependency, no build script. |
| Network | None, at build time or run time. |

The Rust floor is a rolling window, and the policy behind it is
[`spec/rust-msrv-n-minus-2/index.md`](spec/rust-msrv-n-minus-2/index.md).
It exists because healthcare toolchains are approved on a cycle measured in
quarters, so a library demanding the compiler released this month is a
library that cannot be adopted.

Check a build against the floor with:

```sh
cargo +1.99 check --workspace --all-targets
```

If you do not have Rust: <https://rustup.rs>.

## Verifying the install

```sh
er7 --version
printf 'MSH|^~\\&|LAB|ACME|EHR|CLINIC|20260814080000||ADT^A08|MSG1|P|2.5\r' | er7
```

The second prints an outline whose first lines are `MSH-1`, `MSH-2`, and
`MSH-3`. If it does, you are done.

## Uninstalling

Use the tool you installed with:

```sh
brew uninstall er7            # Homebrew
sudo apt remove er7 er7-redact  # apt
winget uninstall er7          # winget
choco uninstall er7           # Chocolatey
scoop uninstall er7           # Scoop
cargo uninstall er7-cli       # cargo: removes `er7`
cargo uninstall er7-redact
```

Nothing is left behind: no config directory is created, no cache is
written, no service is registered.
