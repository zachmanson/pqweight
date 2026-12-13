Status: ready-for-agent

# Custom Signature sizes: `--sig-bytes` / `--pk-bytes`

Grilled 2026-12-11. Tickets in `issues/`, in order 01 → 03.

## Goal

Someone modelling a scheme pqweight doesn't ship (SQIsign, HAWK, MAYO, a SHRINCS draft at some k) gets the same answers the built-in Parameter sets get, from one pair of sizes per run, with the output saying the sizes came from them and not from any spec.

## Decisions

1. **Use case: one fixed pair per run.** No ranges or sweeps. Anyone who wants a sweep can loop in a shell.
2. **Commands: front door, `migrate`, `aggregate`.** That's every command that takes `--scheme`. `table` stays a curated comparison with cited sources. `weight`, `move-cost` and `split-blocks` have nothing to do with signature sizes.
3. **Flags: `--sig-bytes <N> --pk-bytes <M>`.** Both or neither, never with `--scheme`. Where `--scheme` is required (`migrate`, `aggregate`) the pair counts as giving it. Giving only one half is an error that names the missing flag.
4. **Core takes Signature sizes, not a Parameter set.** `migrate()` takes the two numbers it uses (a `SignatureSizes { signature, public_key }` value) plus the extra assumption lines that go with them. `ParameterSet` stays a closed list of cited configurations and gains `.sizes()`. Not `ParameterSet::Custom`: a user-supplied pair isn't a configuration of a named Signature scheme (see **Signature sizes** in `CONTEXT.md`), and a function should ask for what it uses, not for an identity.
5. **Validation.** Whole numbers 1..=4,000,000. Anything bigger couldn't fit in a block under today's rules, and the cap also keeps `inputs × size` from overflowing. Zero, negative, decimal, non-numeric and over-cap values are rejected with a message that names the flag. One fixed signature size per run, so a variable-length scheme is modelled at whatever size is given.
6. **Front door: a seventh row.** `pqweight <txid-or-hex> --sig-bytes N --pk-bytes M` keeps the 6-row comparison and adds one row labelled `custom (N B sig, M B pk)` after the built-in rows. The partially-mapped view adds the same row to its Added weight list. This is unlike `--scheme X`, which prints `migrate`'s output, because comparing against the built-in schemes is the point.
7. **Naming in output.** Human label `custom (N B sig, M B pk)`. In `migrate --json` and `aggregate --json`, `"scheme":"custom"`. Every JSON result, built-in schemes included, gains `"signature_sizes":{"signature":N,"public_key":M}`. The new field doesn't change any existing one, and without it `"custom"` loses the numbers.
8. **Assumptions line.** With custom sizes: "signature size N bytes and public key size M bytes are user-supplied, not taken from any spec". The Falcon padding line stays tied to `--scheme falcon-512`. Custom sizes never get it, even at 666/897.
9. **`--pk-bytes` is the size as pushed on-chain**, wherever a template puts the key (witness item, leaf push, multisig script). A scheme that prefixes a flag byte passes the prefixed size (SHRINCS: 49, not 48). Help text: "public key bytes as pushed on-chain".
10. **Tests.** The refactor (ticket 01) is proved by the existing `migrate` tests passing unchanged. A CLI test checks that `--sig-bytes 2420 --pk-bytes 1312` gives the same weights as `--scheme ml-dsa-44`, with only the label and Assumptions line different.
11. **No ADR.** This is easy to reverse.

## Out of scope

- SHRINCS Signers in `migrate`/the front door. After ticket 01 this is close to free, but each one needs cited sizes and its own assumption lines (flag byte, k, 0xC2 leaf). That's a separate decision. Until then: `--sig-bytes 548 --pk-bytes 49`.
- Custom sizes in `table`.
- Ranges, sweeps, several custom pairs in one run.
- A JSON shape for the front door (still an error, as in the cli-usability spec).
