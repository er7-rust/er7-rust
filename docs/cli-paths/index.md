[er7-rust](../../index.md) → [docs](../index.md) → command line

# Showing every value in an HL7® v2 message by path

The second observation says `BLUE`. A query for its value prints nothing.
Where did it go?

You can find out with the `er7` command. It reads a message locally and
prints the path to each value. This walkthrough uses the
[0.3.0 release](https://github.com/er7-rust/er7-rust/releases/tag/er7-cli-v0.3.0).
With Rust installed, run the following in a terminal.

```sh
cargo install er7-cli --locked --version 0.3.0
```

## Reproduce the missing value

Save these six lines as `report.er7` in an empty directory. Everything in
the file is synthetic. The `T` in `MSH-11` marks it as a test. Keep real
messages and their terminal output out of tickets and screenshots.

```text
MSH|^~\&|LAB|||||||DEMO|T|2.5
PID|1||||EXAMPLE^ELI||||||||555-0101~555-0102
OBX|1|ST|A^Label||A\F\B
OBX|2|ST|B^Colour|BLUE
OBX|3|ST|C^Note||
OBX|4|ST|D^Retired||""
```

In this example the sender intends the fifth field of each `OBX` segment
to hold the value. Ask for field 5 of the second observation. The quotes
keep the shell from interpreting the brackets as a filename pattern.

```console
$ er7 -q 'OBX[2]-5' report.er7
```

The command exits successfully without writing a single byte. The path
is valid. There is no field at that position.

## Read the outline

Omit the query to see where the values actually landed.

```console
$ er7 report.er7
MSH-1       |
MSH-2       ^~\&
MSH-3       LAB
MSH-10      DEMO
MSH-11      T
MSH-12      2.5
PID-1       1
PID-5.1     EXAMPLE
PID-5.2     ELI
PID-13[1]   555-0101
PID-13[2]   555-0102
OBX[1]-1    1
OBX[1]-2    ST
OBX[1]-3.1  A
OBX[1]-3.2  Label
OBX[1]-5    A|B
OBX[2]-1    2
OBX[2]-2    ST
OBX[2]-3.1  B
OBX[2]-3.2  Colour
OBX[2]-4    BLUE
OBX[3]-1    3
OBX[3]-2    ST
OBX[3]-3.1  C
OBX[3]-3.2  Note
OBX[4]-1    4
OBX[4]-2    ST
OBX[4]-3.1  D
OBX[4]-3.2  Retired
OBX[4]-5    ""
```

Look at the last two lines for the second observation. `Colour` is at
`OBX[2]-3.2`, the second component of field 3. The very next value,
`BLUE`, is at **`OBX[2]-4`**. You can copy either label into a query.

```console
$ er7 -q 'OBX[2]-3.2' -q 'OBX[2]-4' report.er7
Colour
BLUE
```

The sender wrote `B^Colour|BLUE`. One pipe starts field 4. To leave
field 4 empty and put the colour in field 5, the sender would need
`B^Colour||BLUE`. Check the sender's field mapping before changing it.
An outline tells you what arrived, and the interface agreement tells you
what belongs there.

The brackets attach to the part that repeats. Compare the second
**segment** in `OBX[2]-4` with the second **repetition of a field** in
`PID-13[2]`. Both numbers start at one.

```console
$ er7 -q 'PID-13[2]' report.er7
555-0102
```

## Count the lines, including the blank one

Keep the original file. The outline shows `A|B` even though the first
observation contains `A\F\B`. The escape represents a literal pipe
inside the value. Use `--raw` to inspect the spelling on the wire.

```console
$ er7 --raw -q OBX-5 report.er7
A\F\B

""
```

Four observations produced **three lines**.

| Observation | Field 5 on the wire | Raw query output |
| --- | --- | --- |
| 1 | `A\F\B` | The literal escape is preserved on line 1 |
| 2 | Absent | No line at all |
| 3 | Present but empty | A blank line, line 2 |
| 4 | Explicit null, `""` | Two quotes on line 3 |

Without `--raw`, both the empty field and the explicit null print as
blank lines. In an update, an explicit null can instruct the receiver
to clear a stored value. If that distinction matters, keep the raw
value and its occurrence together.

**The second output line need not come from the second observation.**
When a field may be absent, query a specific occurrence or walk each
segment in the [Rust API](https://er7-rust.github.io/api/). Pairing
two lists of query results by line number can associate a value with
the wrong observation.

See the [path reference](../../er7-core/docs/paths/index.md) and
[command-line options](../../er7-cli/spec/index.md) for more examples.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
