#!/bin/sh
# Shared by the Homebrew, WinGet, Chocolatey, and Scoop generators. Git Bash has sha256sum.
release_sha256() {
    # Keep the command's exit status, even if it printed a digest first.
    if command -v shasum > /dev/null; then
        result=$(shasum -a 256 < "$1") || return 1
    else
        result=$(sha256sum < "$1") || return 1
    fi
    digest=${result%% *}
    case "$digest" in
        *[!0-9a-f]*) return 1 ;;
    esac
    [ "${#digest}" -eq 64 ] || return 1
    printf '%s\n' "$digest"
}

# Verify just the requested filename. A Windows build downloads only the ZIPs.
verified_archive_sha256() {
    [ -f "$1" ] && [ -s "$1" ] || { echo "Missing or empty archive: $1" >&2; return 1; }
    sha=$(release_sha256 "$1") || { echo "Cannot compute SHA-256: $1" >&2; return 1; }
    sums=${1%/*}/SHA256SUMS
    if ! awk -v name="${1##*/}" -v sha="$sha" '
        { sub(/\r$/, "") }
        $2 == name { count++; if (NF != 2 || "x" $1 != "x" sha) bad = 1 }
        END { exit (count != 1 || bad) }
    ' "$sums"; then
        echo "Expected one matching SHA-256 for ${1##*/} in $sums" >&2
        return 1
    fi
    printf '%s\n' "$sha"
}
