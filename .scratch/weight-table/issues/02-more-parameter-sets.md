Status: done

# Parameter sets ML-DSA-65, ML-DSA-87, SLH-DSA-128f

Spec: `../spec.md` ("Sources and parameter sets").

## Decisions

- Add to `ParameterSet`: ML-DSA-65 (pk 1,952 / sig 3,309), ML-DSA-87 (2,592 / 4,627), FIPS 204 Table 2; SLH-DSA-128f (32 / 17,088), FIPS 205 Table 2. Recheck each number against the FIPS tables while implementing, and cite the table in a code comment.
- Available everywhere `ParameterSet` is: `migrate`, `aggregate`, `move-cost` if it takes a set, the CLI flags and `--json` names.
- Fix the Falcon-512 comment: 666 is the padded `sbytelen` (round-3 spec Table 3.3, PQClean `falcon-padded-512`). PQClean's `falcon-512` CRYPTO_BYTES is 752.
- SHRINCS is not added (k-dependent size; table-only, ticket 03).

## Acceptance

- Unit tests per new set on at least one template's witness size.
- The Second calculation covers all six sets. 0 mismatches on the Fixtures (CI) and the September sample.
- `migration-templates.md` and the README list the new sets.

## Comments

Done 2026-12-04.

- Sizes: the FIPS 204/205 PDFs on nvlpubs.nist.gov returned HTTP 503 during the session, so the numbers were checked against PQClean `api.h` (`ml-dsa-65`, `ml-dsa-87`, `sphincs-sha2-128f-simple`, `sphincs-shake-128f-simple`, `falcon-512` 752, `falcon-padded-512` 666), not the FIPS tables themselves. The code comment cites the FIPS tables and says it was cross-checked against PQClean. **Open:** read FIPS 204 Table 2 and FIPS 205 Table 2 directly once NIST is reachable, before anything cites them.
- Closed 2026-12-04: read FIPS 204 Table 2 (printed page 16) and FIPS 205 Table 2 directly from nvlpubs.nist.gov. ML-DSA-44 1,312 / 2,420, ML-DSA-65 1,952 / 3,309, ML-DSA-87 2,592 / 4,627, SLH-DSA-128s 32 / 7,856, SLH-DSA-128f 32 / 17,088 (pk / sig bytes; SHA2 and SHAKE share a row). All match the code.
- Second calculation: 0 mismatches at all six sets on the Fixtures and on the September sample (14,692 txs, 25,154 mapped inputs per set). Recorded in `docs/coverage/2026-09-sample.md`, "Three more parameter sets". The Apr-Jun sample was not re-run (the ticket doesn't ask for it).
- `move-cost` takes no parameter set, so it's unchanged.
- Review: the CLI's name lookup kept an exhaustive `match` in `scheme_name` (compile-time check) and `parse_scheme` searches a `PARAMETER_SETS` list through it. The unknown-scheme error now lists all six names (test). Glossary fixes: "variants" → "parameter sets" in migration-templates.md, README says "post-quantum signatures". CI comment says six sets. Left alone: sizes appear both in the rustdoc and the match arms (the ticket asks for the citation), and `signature_size`/`public_key_size` are two matches on the same enum (pre-existing).
