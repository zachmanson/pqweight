Status: ready-for-agent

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
