# Benchmarks

Measured numbers for the operations that dominate an ER7 workload, plus
the machine they came from and the caveats that make them meaningful.
Covers both `er7` and `er7-redact`; `serde-er7` has none — it wraps
`er7`'s own tree in Serde impls with no processing pass of its own to
measure separately.

The reader-friendly version is <https://er7-rust.github.io/benchmarks/>.

## `er7`

The benchmarks live in [`er7-bench/`](er7-bench/), a workspace member that
is **not published**. It exists so that `er7-core` can keep both
`[dependencies]` and `[dev-dependencies]` empty — a rule its own test
enforces — while Criterion lives one directory over, where it cannot reach
the audit surface of the crate being measured.

### Running them

```sh
cargo bench -p er7-bench

# Record a baseline, change something, then compare against it.
cargo bench -p er7-bench --bench er7 -- --save-baseline before
cargo bench -p er7-bench --bench er7 -- --baseline before

# One group only.
cargo bench -p er7-bench --bench er7 -- parse
```

Criterion writes an HTML report to `target/criterion/report/index.html`.

### The inputs

Two synthetic messages — never real patient data, per
[family policy §1.4](spec/01-family-policy/index.md) — chosen to bracket
what production traffic looks like.

| Input | Shape | Size | Segments |
| ----- | ----- | ---- | -------- |
| **small** | An `ADT^A08`: `MSH`, `EVN`, `PID`, `PV1` | 177 bytes | 4 |
| **large** | An `ORU^R01` with 200 `OBX` segments, each followed by an `NTE` carrying an escape sequence | 21,520 bytes (21.0 KiB) | 402 |

The small message is the shape most interfaces move in bulk. The large one
is the shape that decides whether a parser is fast enough for a day's
traffic.

### Results

Parsing, writing and escapes measured **2026-12-25**. Apple M4 Max, macOS 27.2.1, `rustc 1.100.1`,
`aarch64-apple-darwin`, release profile, which has overflow checks on. Criterion,
100 samples per benchmark; the figure is Criterion's estimate and the bracket
is its confidence interval. Queries were remeasured separately below.

Turning overflow checks off made no measurable difference.

#### Parsing

| Benchmark | Time | Throughput | Derived |
| --------- | ---- | ---------- | ------- |
| `parse/small` | 2.32 µs [2.29 – 2.36] | 72.6 MiB/s | ≈ 430,000 messages/second |
| `parse/large` | 237.0 µs [234.1 – 239.8] | 86.6 MiB/s | ≈ 4,200 messages/second, ≈ 590 ns/segment |

Parsing is the expensive half of a round trip, and throughput improves with
message size: the large message parses at a higher rate per byte than the
small one, because per-message fixed costs amortise away.

#### Writing

| Benchmark | Time | Derived |
| --------- | ---- | ------- |
| `render/small` | 384 ns [378 – 390] | ≈ 2.6 million messages/second |
| `render/large` | 22.4 µs [22.1 – 22.7] | ≈ 44,600 messages/second |
| `render/large_crlf_trailing` | 22.3 µs [22.0 – 22.6] | Non-default terminator and a trailing terminator cost nothing measurable |

Writing is roughly **10× cheaper than parsing** on the large message. That
matters for the common integration shape: parse once, edit, write many.

#### Escape sequences

| Benchmark | What it measures | Time |
| --------- | ---------------- | ---- |
| `escape/escape_plain` | A value with nothing to escape — the common case | 9.1 ns [9.0 – 9.2] |
| `escape/escape_delimited` | A value full of delimiters | 108.9 ns [107.9 – 110.1] |
| `escape/unescape_sequenced` | A value full of escape sequences to decode | 153.1 ns [151.1 – 155.2] |
| `escape/tokenize_sequenced` | Iterating the sequences without decoding | 103.5 ns [101.9 – 105.2] |

The plain case is the one to watch: escaping a value that needs no escaping
costs about ten nanoseconds and does not allocate, which is what keeps
whole-message writing cheap.

#### Queries

Measured **2026-12-27** on the 402-segment fixture with 100 Criterion
samples per case. The first and last notes have distinct, equal-length
markers. Assertions check both results before timing. The intervals are
wide on this run. Avoid comparing these times with the December 25 run.

| Benchmark | Query | Time |
| --------- | ----- | ---- |
| `query/field` | `PID-3` | 3.74 µs [2.65 – 4.93] |
| `query/subcomponent` | `PID-3.4.2` | 0.97 µs [0.63 – 1.34] |
| `query/first_note` | `NTE-3` | 1.57 µs [0.50 – 2.98] |
| `query/last_segment` | `NTE[200]-3` | 27.01 µs [19.53 – 35.44] |
| `query/all_segments` | `query_all("OBX-5")`, 200 matches | 149.81 µs [108.71 – 193.52] |

`query` stops at the requested match. A late match or a miss can require
scanning the entire message. `query_all` visits all segments. Older runs
labelled `last_segment` used `NTE-3`, which finds the first note.

### Optimisation history

Changes made because a benchmark said so, rather than because the code
looked slow:

| Change | Effect |
| ------ | ------ |
| [`821a7dc`](https://github.com/er7-rust/er7-rust/commit/821a7dc) *Stop `query` walking the whole message to return one value* | `query/field` −85%, `query/subcomponent` −92%. Those early matches no longer require scanning the remaining segments |

### How to read these numbers, and how not to

1. **These are single-machine measurements.** Load, hardware, message
   shape and the position of a match affect timing. Repeat the relevant
   case locally before drawing performance conclusions.
2. **No comparison to other libraries is claimed here.** Benchmarking
   someone else's library fairly is hard, and benchmarking it unfairly is
   worse than not doing it. [`COMPARISONS.md`](COMPARISONS.md) compares
   design and scope, on the record, without inventing numbers.
3. **Criterion's outlier counts are not noise to ignore.** Runs on a laptop
   routinely report 5–9% high-severe outliers from scheduling. Compare
   against a saved baseline on the same machine rather than against a
   number in this file.
4. **Nothing here is a latency guarantee.** These are library operations,
   not an end-to-end interface benchmark; a real feed spends most of its
   time in I/O, TLS, and the receiving system.

### Fuzzing

Performance work is only safe next to correctness work. The crate carries
`cargo-fuzz` targets alongside these benchmarks:

```sh
cd er7-core && cargo +nightly fuzz run parse_roundtrip -- -max_total_time=60
```

Nine targets include `parse_roundtrip`, `parse_with_total`, `escape_roundtrip`, `query_paths`, `malformed_header`, `escape_custom_delimiters`, `repeating_fields`, `batch_readers`, and `redact`. See [`er7-core/fuzz/`](er7-core/fuzz/) and
[`er7-core/spec/13-testing-strategy/index.md`](er7-core/spec/13-testing-strategy/index.md)
§13.6, which cites the actual run counts.

## `er7-redact`

The benchmarks live in
[`er7-redact-bench/`](er7-redact-bench/), a workspace member that is
**not published** — the same reasoning as `er7-bench`, one directory
over: `er7-redact` carries exactly one runtime dependency and, until this
crate existed, zero development ones too, and Criterion's own tree stays
out of that count.

### Running them

```sh
cargo bench -p er7-redact-bench

# Record a baseline, change something, then compare against it.
cargo bench -p er7-redact-bench --bench er7-redact -- --save-baseline before
cargo bench -p er7-redact-bench --bench er7-redact -- --baseline before
```

### The inputs

The single-message case uses an eight-segment synthetic HL7® v2
`ADT^A08`. The batch holds 50 copies. Criterion excludes parsing and
fixture cloning. It retains the edited messages and returned reports
until timing ends in both cases. Batch timing includes collecting the
50 reports into a vector.

### Results

Measured **2026-12-27** on macOS arm64 with `rustc 1.100.1` in the release
profile. Each row gives the Criterion estimate and confidence interval
from 100 samples. The wide intervals make precise ratios unreliable.

| Benchmark | Time | Work |
| --------- | ---- | ---- |
| `redact/small` | 491 µs [329 – 671] | One message |
| `redact/known_value_sweep_long_note` | 1.54 ms [1.09 – 2.01] | Adds a repeated note and callback number |
| `redact/batch_of_50` | 68.65 ms [47.08 – 92.18] | 50 messages, about 1.37 ms each |
| `posture/accept_by_default` | 981 µs [747 – 1,226] | `Policy::patient_identifiers()` |
| `posture/accept_without_known_values` | 568 µs [378 – 788] | Same policy with `search_known_values(false)` |
| `posture/reject_by_default` | 1.10 ms [0.83 – 1.41] | `Policy::all_but_the_header()` |

The two accept policies differ by about 412 µs at their point estimates.
Their intervals overlap. The default search checks for values repeated in
uncovered text, such as a name in a note
([`er7-redact` §2.10](er7-redact/spec/02-redaction-model/index.md)).

### How to read these numbers, and how not to

The same four cautions as `er7`'s own results apply here without
qualification — see above. One addition specific to this crate:
**redaction cost is not de-identification cost.** Whether a message ends
up de-identified is a property of the policy you write, not of how fast
this crate applies it — see
[`er7-redact` §5.5](er7-redact/spec/05-built-in-policies/index.md).


## Peak memory and time on large inputs

Measured 2026-11-26 on macOS arm64, release build, with `/usr/bin/time -l`
(peak resident set size) on two synthetic inputs. The inputs are a batch of
10,000 four-segment ADT messages (2.0 MB), and one message whose `PID-3`
has 100,000 repetitions (1.7 MB). Single runs, so read these as rough
figures, not confidence intervals.

### `er7-redact` CLI, built-in policy

| Input, mode | Before | After |
| ----------- | ------ | ----- |
| batch, normal output | 0.19 s, 115 MiB | 0.14 s, 73 MiB |
| batch, `--uncovered` | 0.20 s, 118 MiB | 0.30 s, 118 MiB |
| 100,000 repetitions, normal output | **≈ 9 min** (533–559 s), 161 MiB | 0.17 s, 160 MiB |
| 100,000 repetitions, `--uncovered` | ≈ 8–9.5 min, 160 MiB | 0.18 s, 183 MiB |

Two changes made the difference:

- **The known-value sweep was quadratic.** Every unnamed leaf was compared
  with every collected value, and every new value was checked against the
  whole list. With 5,000, 10,000, and 20,000 repetitions it took 1.05 s,
  4.31 s, and 19.2 s; with the sweep off, under 0.1 s. Because the sweep is
  on by default and the input is untrusted, this was a denial-of-service
  vector. The first fix indexed values by their first word, so a leaf was only
  checked against values that could start at one of its word boundaries
  (`er7-redact` spec §2.10). The same three sizes then took 0.01–0.02 s.
  The index cost about 20 MiB on the 100,000-repetition message.
- **The uncovered list is only computed for `--uncovered`.** Normal output
  no longer builds and keeps a list of every gap in every message, which
  is the 115 → 73 MiB drop on the batch.

### Many collected values sharing one word, 2026-12-15

`shared_first_word` collects `sample 0`, `sample 1`, and so on from
`ZXX-1` and checks the same number of `sample missing` notes in `ZXX-2`.
The first index compared every value at every occurrence of `sample`.
The revised index chooses the word with the fewest candidates so far.

| Values and notes each | First word | Least populated word |
| ---: | ---: | ---: |
| 512 | 0.959 ms | 0.296 ms |
| 1,024 | 3.36 ms | 0.589 ms |
| 2,048 | 13.4 ms | 1.23 ms |
| 4,096 | 54.6 ms | 2.46 ms |

Criterion point estimates on a busy Apple Silicon Mac with Rust 1.100.1.
These local runs show how this input scales. The other tables retain
their original measurement dates. To repeat the comparison, use
`--save-baseline shared-before` on the first implementation and
`--baseline shared-before` on the second with this command.

```sh
cargo bench --locked -p er7-redact-bench --bench er7-redact -- \
  shared_first_word --sample-size 10 --warm-up-time 1 --measurement-time 2 --noplot
```

Values that differ only in punctuation can share all their words, and
punctuation-only values need separate searches. Both cases can still
require quadratic work.

### `serde-er7`, five JSON serializations of a parsed message

| Input | Parse only | Before: + 5× `serde_json::to_vec` | After |
| ----- | ---------- | ---------------------------------- | ----- |
| 100,000 repetitions | 77 MiB | 298 ms, 154 MiB | 13 ms, 81 MiB |
| batch of 10,000 | 95 MiB | 315 ms, 160 MiB | 24 ms, 124 MiB |

Every level used to clone its children into wrapper types before
serializing them. A private borrowing serializer now writes the same
shape from the `er7` tree directly (`serde-er7` spec §6.4). The output was
byte-identical before and after: 19,446,325 and 27,372,875 bytes.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
