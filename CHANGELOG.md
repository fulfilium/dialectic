# Changelog

## Unreleased

- `dialectic indirect NAME --why TEXT WRITE` marks a prediction, a reading or a paper as bearing on its claim only
  indirectly: its cell stands in for the thing the claim is about, as a control run does. The new event `Indirect`
  leaves every earlier event as it was, so stores already written read as before.
  - An indirect record's ratio moves one step toward 1 on the coarse scale. The step adds to a tuned mark's and to a
    paper's scope.
  - Its cell is no tested pool of the claim: `tested_pools` in `json` and the `cells` column of `show` count only
    pools with direct evidence, and the Beta of the next-cell generality is found from the direct evidence alone. The
    belief keeps the discounted ratio.
  - GRADE's `indirectness` is added to the claim's downgrades.
  - The store refuses a second mark on a record, a mark on a name with no record, on a claim, or dated before its
    record. A mark may follow the outcome. An untrusted writer's mark is a claim.
  - `json` adds `"indirect": true|false` to each entry of a claim's `evidence`. `show` lists the marked records on a
    line `indirect: ...`, after `withdrawn:` where there is one.
- The library's `belief::movement` takes the steps toward 1 (`Evidence::steps`) where it took a `Tuning`, and
  `belief::tested_log_ratios` gives the pools tested directly. `Evidence` has a field `directness`.
