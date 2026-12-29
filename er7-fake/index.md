# er7-fake

Synthetic HL7® v2 messages in the ER7 encoding, for tests and
demonstrations. Install with `cargo add er7-fake`.

```rust
use er7_fake::{Faker, Kind};

let message = Faker::with_seed(7).message(Kind::AdtA01)?;
assert_eq!(message.query("MSH-11")?.as_deref(), Some("T"));
```

The example uses `?` inside a function returning `Result`. See the
synthetic data rules in
[`spec/index.md`](spec/index.md). On the command line it is `er7 fake`,
from [`er7-cli`](../er7-cli/index.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
