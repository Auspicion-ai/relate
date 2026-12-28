---
type: adr
area: cypher
claim: 1598be12c273e1527f98318579a348270d4083ad
date: 2026-12-28
deciders: the maintainers
name: 0811-octet-length-unlisted
status: proposed
tags:
  - cypher
  - functions
title: Admit octet_length as an engine-only, callable, unlisted built-in function
REFERENCES:
  - "[[adr/0497-catalogue-corpus-alignment]]"
  - "[[adr/0542-engine-only-callable-unlisted-functions]]"
---

# 0811: Admit octet_length as an engine-only, callable, unlisted built-in function

## Context

[ADR-0497](./0497-catalogue-corpus-alignment.md) aligned the built-in function
catalogue with the Cypher-25 corpus and settled four release-status rules: a
name is default-surface (implemented, advertised, callable), preview-gated,
removed, or added from the corpus.
[ADR-0542](./0542-engine-only-callable-unlisted-functions.md) added a fifth
class — engine-only, callable, unlisted: a name the engine owns, outside the
corpus, working in every build and dialect with no opt-in, and absent from
`SHOW FUNCTIONS`. Its first member is the text-bar helper. Its admission test
asks three things of a name — not in the corpus, no preview-flag lifecycle,
behaviour fully specified by the engine's own documentation — and its Exit
clause hands any name a reference server or an approved CIP later adds back
to ADR-0497's rules, to be reconciled by a new ADR.

The engine already carries `octet_length` in three places and binds it in
none:

- the executor's builtin dispatch row
  (`relate/relate-executor/src/eval/function/registry.rs`) points at its
  implementation in `relate/relate-executor/src/eval/function/string/mod.rs`:
  a string argument yields its length **in bytes** (`s.len()` over the UTF-8
  text), `null` yields `null`, and any other argument is a typed type error;
- the planner's arity table
  (`relate/relate-planner/src/expr_check/function_meta.rs`) carries its
  one-argument row.

It is in neither `KNOWN_FUNCTIONS` nor `UNADVERTISED_FUNCTIONS`
(`relate/relate-front/src/validate/functions.rs`), so `is_known_function`
rejects the name and a call fails as an unknown function at the front end —
before the dispatch row is ever reached. The body, the dispatch row and the
arity row are unreachable today.

A byte length and a character count are different answers, and the difference
is the point: `octet_length('é')` is `2` where `char_length('é')` — the
catalogue's own character count, over the same string — is `1`. A consumer
that sizes stored text, a storage figure or a cap stated in bytes, has no
spelling for it while the name is unbound; nothing else in the built-in
catalogue returns a string's byte length.

None of ADR-0497's four rules fits the name. It is not default-surface: the
corpus catalogue does not carry it, so a `SHOW FUNCTIONS` row would add a row
the corpus lacks, and the spec harness compares that catalogue row for row.
It is not preview-gated: it has no proposal lifecycle to graduate through. It
is not removed, and it is not added from the corpus. It is ADR-0542's fifth
class exactly.

## Decision

`octet_length` is admitted as an engine-only, callable, unlisted built-in
function — the second member of ADR-0542's class.

- **Mechanism.** The name joins `UNADVERTISED_FUNCTIONS` in
  `relate/relate-front/src/validate/functions.rs`, the list the
  lowering-internal names already use. It is not added to `KNOWN_FUNCTIONS`
  and not to the preview-gated table. `is_known_function` reads both lists,
  so the front end binds it; the catalogue is derived from `KNOWN_FUNCTIONS`
  alone, so `SHOW FUNCTIONS` never lists it; the executor's dispatch row and
  the planner's arity row already stand and move by nothing.
- **Admission test (ADR-0542), met.** *(i) Not in the corpus:* the alignment
  record's catalogue arithmetic leaves no room for the name among the
  corpus's distinct function names, and the corpus catalogue lists
  `ShowFunctions.feature:168` as `nullIf` and `:169` as `path_length` — the
  two lines its byte-ordered position falls between, with no line of its own.
  *(ii) No preview-flag lifecycle:* no preview-table entry and no proposal to
  track. *(iii) Behaviour fully specified by the engine's own documentation:*
  this ADR and a row under the functions reference's `## Unlisted functions`
  section ([docs/reference/functions.md](../reference/functions.md)), which
  ADR-0542 makes the only place such a name is documented.
- **Behaviour.** One string argument; the result is that string's UTF-8 byte
  length as an integer; a `null` argument yields `null`; a non-string
  argument is a typed type error; the arity is one. The function is
  deterministic, its output is bounded by the argument's own byte length, and
  it has no silent default.
- **The corpus reading is recorded as it stands.** The first-hand read of the
  corpus catalogue, and of a reference server's answer for the name, is owed.
  If either carries it, ADR-0542's Exit clause applies: ADR-0497's rules
  govern from then on, the class no longer covers the name, and the semantics
  are reconciled by a new ADR.

**What this decision does not do.** It moves no implementation site: the
registry edit, the documentation row, the tests and the change fragment land
in the change that carries this decision. It changes no arity, adds no
catalogue row, mints no preview gate, and withdraws no existing row.

## Alternatives considered

- **Advertise the name in the catalogue (`KNOWN_FUNCTIONS`).** It adds a
  `SHOW FUNCTIONS` row the corpus does not have and regresses the harness's
  catalogue comparison; ADR-0497's rules want a corpus or proposal basis for
  an advertised name. Rejected.
- **Gate it behind a preview flag.** The flag registry exists for names
  tracking a future corpus, and an opt-in hides an implemented, spelled name
  that has no lifecycle to graduate through. Rejected.
- **Withdraw the three existing rows and leave the name unknown.** It removes
  a correct, already-implemented behaviour and leaves a consumer with no
  spelling for a string's byte length. Rejected.
- **Compute the byte length in the consumer.** No surface exposes a value's
  byte length, so every client would re-derive it, and the engine produces
  the figure deterministically. Rejected.

## Consequences

- The set of callable names is no longer a subset of the advertised names
  plus the lowering internals: the unadvertised list carries a second
  documented reason to exist, and review checks a new entry against
  ADR-0542's admission test.
- Discoverability rests on the functions reference, not on `SHOW FUNCTIONS`.
  The advertised catalogue and its count are unchanged.
- Clients and tools that enumerate the catalogue will not see the name; that
  is intended.
- No lockstep row is owed, and that is recorded rather than assumed: the
  executor's dispatch row carries the floor arity, which the registry's
  lockstep test skips, while the planner's one-argument row pins the call
  shape. ADR-0542's Contract clause expects an engine-only name's arity to be
  pinned by the lockstep test directly, and for this name the floor skip is
  what answers — so no new row is minted and the gap is written down here.
- If a reference server or an approved CIP later carries the name,
  ADR-0542's Exit clause hands it to ADR-0497 and a new ADR reconciles the
  semantics.

## Later references

None yet.
