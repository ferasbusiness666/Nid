# .docx round-trip fidelity corpus

Starting in Phase 2 this directory holds real sample `.docx` files (plain
letter, doc-with-table, doc-with-image, …) plus the harness asserting that
`open → save → reopen` produces a semantically equivalent document.

Per PROJECT_SPEC §6 and §9 this suite is a release gate, not a nice-to-have —
it is what earns the "opens real Word files" claim.
