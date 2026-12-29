Status: ready-for-agent

# PR #4 review findings

Two-axis review of `main...7ff0064`, 2026-12-28. No wrong weights found. The "Before merge" items were fixed on 2026-12-28.

## Before merge

- [x] The PR description doesn't mention that `migrate --json`'s `fee.difference` changed from absolute to signed (7ff0064). Add it under Merge Danger.
- [x] `docs/coverage/2026-12-key-types.md:116`: "single-key spend" should be "Wallet spend" (glossary).
- [x] `docs/coverage/2026-12-key-types.md:17`: "a factor of 6 apart" is SHRINCS alone (6.1x). P-521 + SHRINCS is 5.3x.

## Needs a decision

- [x] Story 5 says each row's assumptions name a source. `ParameterSet::assumptions` (`crates/pqweight/src/migration.rs:77`) cites none for ML-DSA, SLH-DSA or Falcon, and the default comparison prints no sources. Add the citations, or narrow story 5 to the proposal signers (all ticket 03 asked for)?
- [x] `aggregate` doesn't print the contract caveats of decisions 13 and 14. The README says its assumptions cover sizes only. Accept or add?

Decided 2026-12-29:

- Story 5: citations added for every Parameter set, so `migrate` and `aggregate` state them. The default comparison still names no sources, on purpose. Story 5 is reworded to say so.
- `aggregate`: accepted, with one fixed line pointing to `migrate` and the templates document (spec decision 16).

## Optional cleanup

All that is left. None of it blocks the merge.

- [ ] The seven proposal signers are listed in both `crates/pqweight/src/table.rs:217` and `crates/pqweight-cli/src/main.rs:1631`. One list on `ProposalSigner` would stop them drifting.
- [ ] `migrated_signatures` and `migrated_witness_size` (`migration.rs:585`, `:647`) match on the same spend types and must be kept in step by hand. Predates this PR.
- [ ] `scripts/second-calculation.py:637`: `table_rows` rebuilds the leaf that `migrate_wallet_spend` provides.
- [ ] `crates/pqweight-cli/tests/cli.rs`: `COMPARED` repeats `COMPARISON`, and `label()` repeats the flags in `PROPOSAL_SCHEMES`.
- [ ] `main.rs:1660` `scheme_name` covers only Parameter sets; the comment at `main.rs:485` should say Signer.
- [ ] "Size check" has no glossary entry.
