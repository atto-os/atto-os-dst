# Test Configs (attos-dst)

## What a config pins

A DST run is reproducible only if everything outside the code is
pinned: the test binary, the device manifest, the event schema
version, and the simulator build. `Config` captures exactly those
four fields; nothing else varies between runs of the same config.

## Validation

`validate()` fails closed: empty fields are rejected with a
field-specific error, and any field containing whitespace or control
characters is rejected as `BadChars`. A validated config is a
guarantee — downstream code never re-checks.

## Fingerprint and seed

`fingerprint()` is FNV-1a over the canonical field order
(binary, devices, event_schema, sim_build) mixed with a golden-ratio
constant. `seed()` derives from the fingerprint. Both are pure
functions of the config: no clock, no platform entropy, so two
machines running the same config derive identical seeds.

## Conventions

- Model checks are not implementation proofs: a stable fingerprint
  says the configs match, not that the test passed.
- Changing any pinned field changes the fingerprint — that is the
  point: a schema bump is a new test identity.
