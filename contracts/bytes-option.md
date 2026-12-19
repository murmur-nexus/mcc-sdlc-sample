# Contract: tally --bytes (card 1)

Setup for scenarios: `cargo build`, `T=target/debug/tally`, `printf 'a b\nc\n' > a.txt` (6 bytes), `printf 'x\n\n\n' > b.txt` (4 bytes), `: > e.txt` (0 bytes), `printf 'é\n' > u.txt` (3 bytes, 2 chars).

| id | kind | criterion | how to observe | pass when |
|----|------|-----------|----------------|-----------|
| C1 | new | `--bytes` on one file prints only its byte count | scenario: `$T --bytes a.txt` | stdout is exactly `6\n`; exit 0; stderr empty |
| C2 | new | with several inputs, one count per line in input order | scenario: `$T --bytes b.txt a.txt e.txt` | stdout is exactly `4\n6\n0\n`; exit 0 |
| C3 | new | `--bytes` counts bytes, not characters | scenario: `$T --bytes u.txt` | stdout is exactly `3\n` |
| C4 | new | `--bytes` on stdin prints only the count | scenario: `printf 'one two\nthree\n' \| $T --bytes` | stdout is exactly `14\n`; exit 0 |
| C5 | new | `--bytes --json` prints only the bytes field, one JSON object per input in order, either option order | scenario: `$T --bytes --json b.txt a.txt` and `$T --json --bytes b.txt a.txt` | stdout is exactly `{"bytes":4}\n{"bytes":6}\n` for both; no `file`, `lines` or `words` in output |
| C6 | new | `--help` mentions `--bytes` | scenario: `$T --help` | exit 0; stdout contains `--bytes` |
| C7 | new | `--bytes` does not hide errors: a missing file still exits 2 and names the file | scenario: `$T --bytes a.txt /no/such/file` | exit code 2; stderr contains `/no/such/file` |
| C8 | keep | without `--bytes`, plain output is unchanged | scenario: `$T a.txt b.txt` | stdout is exactly `2 3 6 a.txt\n3 1 4 b.txt\n` |
| C9 | keep | without `--bytes`, `--json` output is unchanged | scenario: `$T --json a.txt` | stdout is exactly `{"file":"a.txt","lines":2,"words":3,"bytes":6}\n` |
| C10 | keep | `--lines` still prints only line counts after `--bytes` exists | scenario: `$T --lines b.txt a.txt` and `$T --lines --json a.txt` | stdout is exactly `3\n2\n` and `{"lines":2}\n` |
| C11 | keep | `--version` and unknown options behave as before | scenario: `$T --version`; `$T --bogus` | `--version` stdout equals `tally 0.1.0\n`; `--bogus` exits 2 |
| C12 | keep | existing baseline proofs still pass | test (guard): `cargo test --test e2e_baseline` | 5 tests run, 5 passed, 0 failed |

Proofs for C1-C7 and C10 are in `tests/e2e_bytes_option.rs`.
