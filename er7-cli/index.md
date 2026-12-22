# er7-cli

The `er7` command: read, query, normalize, and fake HL7® v2 messages in
the ER7 pipe-hat encoding.

```sh
cargo install er7-cli    # from a checkout; installs `er7`

er7 message.er7                 # every value with the path that names it
er7 -q PID-5.1 message.er7      # the values at a path
er7 -n -t lf message.er7        # canonical ER7
er7 fake                        # one synthetic ADT^A01
er7 fake oru-r01 -c 10 -s 1     # ten results, repeatable
```

The contract is [`spec/index.md`](spec/index.md).

---

HL7®, and FHIR® are the registered trademarks of Health Level Seven
International and their use of these trademarks does not constitute an
endorsement by HL7.
