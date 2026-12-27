"""Read the auditable inventory from a single-platform scratch image."""

import io
import json
from pathlib import Path
import struct
import subprocess
import tarfile
import zlib


def cargo_metadata(root, triple, offline):
    cmd = ["cargo", "metadata", "--locked", "--filter-platform", triple, "--format-version", "1"]
    if offline:
        vendor = Path(root) / ".container-cache" / "vendor"
        cmd.extend(["--offline", "--config", 'source.crates-io.replace-with="vendored-sources"',
                    "--config", "source.vendored-sources.directory=" + json.dumps(str(vendor))])
    return json.loads(subprocess.check_output(cmd, cwd=root))


def elf_packages(binary):
    # Both supported targets use little-endian ELF64. Section names are
    # offsets into the section name string table, indexed by e_shstrndx.
    if not binary.startswith(b"\x7fELF\x02\x01"):
        raise ValueError("expected little-endian ELF64")
    table, = struct.unpack_from("<Q", binary, 40)
    size, count, strings = struct.unpack_from("<HHH", binary, 58)

    def section(index):
        offset, length = struct.unpack_from("<QQ", binary, table + index * size + 24)
        return binary[offset:offset + length]

    names = section(strings)
    for index in range(count):
        start, = struct.unpack_from("<I", binary, table + index * size)
        if names.startswith(b".dep-v0\0", start):
            return json.loads(zlib.decompress(section(index)))["packages"]
    raise ValueError("missing .dep-v0 inventory")


def layer_packages(layer, name):
    with tarfile.open(fileobj=io.BytesIO(layer)) as archive:
        for member in archive:
            if member.isfile() and Path(member.name) == Path("usr/bin") / name:
                return elf_packages(archive.extractfile(member).read())
    return None


def check_components(packages, components):
    def identities(items):
        return sorted((item["name"], item["version"]) for item in items)

    embedded = identities(packages)
    expected = sorted(embedded + [("musl", "static-via-rustc")])
    stated = identities(components)
    if not embedded or expected != stated:
        raise ValueError(f"SBOM mismatch: expected {expected}, got {stated}")
