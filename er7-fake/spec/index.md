# er7-fake specification

[er7-rust](../../index.md) → [er7-fake](../index.md) → spec

Synthetic HL7® v2 messages in ER7, for tests and demonstrations. The
messages are made to look plausible, not to conform to any HL7 v2 profile:
this family has no segment dictionary and validates encoding only.

## Rules

| ID | Rule | Tests (`tests/main.rs`) |
| -- | ---- | ----------------------- |
| F1 | Every message parses and passes `validate` | `every_message_is_valid_and_round_trips` |
| F2 | A message renders back to the text generated | `every_message_is_valid_and_round_trips` |
| F3 | A seed fixes the output for one release; the clock is never read | `a_seed_determines_the_output` |
| F4 | Every value is visibly invented | `every_message_is_marked_as_a_test` |
| F5 | Every date and time exists, and is written `YYYYMMDD` or `YYYYMMDDHHMMSS` | `every_date_and_time_exists` |

## What marks a message as invented (F4)

- MSH-11, the processing ID, is `T`.
- MSH-10 and PID-3.1 start with `FAKE`.
- Family names are words such as `EXAMPLE` and `TESTPATIENT`.
- Telephone numbers are 555-0100 to 555-0199, the range reserved for fiction.
- PID-8, the sex, is `F`, `M`, `O`, or `U`.
- Addresses are on `EXAMPLE STREET` in `TESTVILLE`, state `ZZ`.

## Kinds

`ADT^A01` and `ADT^A08` carry MSH, EVN, PID, and PV1. `ORU^R01` carries
MSH, PID, OBR, and one OBX with a glucose value and a matching `L`, `N`, or
`H` flag.

## Mutation testing

`cargo mutants -p er7-fake` (cargo-mutants 27.1.0, 2026-12-23): 20 mutants. 11
were caught, 3 did not compile, and 6 survived, in the dates, times, and picked
values that no test read. The tests for F4 and F5 now catch all six.

## Dependencies

`er7`, and `fastrand` for random numbers. A generator is not written here:
it needs wrapping arithmetic, which the workspace's
[checked-arithmetic rules](../../spec/rust-checked-arithmetic/index.md)
leave to vetted dependencies. It is not cryptographic.

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
