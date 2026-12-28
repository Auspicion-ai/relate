### Added

- `octet_length(s)` returns the length of a string in UTF-8 bytes — the byte
  count, where `char_length(s)` counts characters. It is callable in every
  build and dialect but deliberately absent from `SHOW FUNCTIONS` (ADR-0811,
  ADR-0542): the name was already registered in the executor and the planner
  and is now bindable from Cypher.
