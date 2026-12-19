# Contract: tally --lines (card 1)

Setup for scenarios: `cargo build`, `T=target/debug/tally`, `printf 'a b\nc\n' > a.txt` (2 lines), `printf 'x\n\n\n' > b.txt` (3 lines), `: > e.txt` (empty, 0 lines).

| id | kind | criterion | how to observe | pass when |
|----|------|-----------|----------------|-----------|
| C1 | new | `--lines` on one file prints only its line count | scenario: `$T --lines a.txt` | stdout is exactly `2\n`; exit 0; stderr empty |
| C2 | new | with several inputs, one count per line in input order | scenario: `$T --lines b.txt a.txt e.txt` | stdout is exactly `3\n2\n0\n`; exit 0 |
| C3 | new | `--lines` on stdin prints only the count | scenario: `printf 'one two\nthree\n' \| $T --lines` | stdout is exactly `2\n`; exit 0 |
| C4 | new | `--lines --json` prints only the lines field, one JSON object per input in order | scenario: `$T --lines --json b.txt a.txt` and also `$T --json --lines b.txt a.txt` | stdout is exactly `{"lines":3}\n{"lines":2}\n` for both orders; no `file`, `words` or `bytes` in output |
| C5 | new | `--help` mentions `--lines` | scenario: `$T --help` | exit 0; stdout contains `--lines` |
| C6 | new | `--lines` does not hide errors: a missing file still exits 2 and names the file | scenario: `$T --lines a.txt /no/such/file` | exit code 2; stderr contains `/no/such/file` |
| C7 | keep | without `--lines`, plain output is unchanged | scenario: `$T a.txt b.txt` | stdout is exactly `2 3 6 a.txt\n3 1 4 b.txt\n` |
| C8 | keep | without `--lines`, `--json` output is unchanged | scenario: `$T --json a.txt` | stdout is exactly `{"file":"a.txt","lines":2,"words":3,"bytes":6}\n` |
| C9 | keep | `--version` and unknown options behave as before | scenario: `$T --version`; `$T --bogus` | `--version` stdout equals `tally 0.1.0\n`; `--bogus` exits 2 |
| C10 | keep | existing baseline proofs still pass | test (guard): `cargo test --test e2e_baseline` | 5 tests run, 5 passed, 0 failed |
