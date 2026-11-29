# dialectic

Dialectic is a tool for keeping science as data. A research project writes down its claims, the predictions it
registers before each experiment, and the runs and papers that bear on them. From these records dialectic computes
four things for each claim: a *belief* (the probability that the claim is true where it was tested), a *generality*
(the probability that it holds in the next cell of its scope), a *confidence* (how much evidence, and how good, stands
behind the belief), and a *usefulness* (how much the claim matters to the project's goal). It then prices each open
test by how much it could teach about what matters.

Belief and confidence follow practice that large communities already use. Each prediction names the rival
explanation it tests against, as in Heuer's Analysis of Competing Hypotheses, and states before the run how likely it
is to hold under the claim and under the rival. The outcome updates the belief by Bayes' rule in log-odds, with the
ratio rounded to a coarse scale (1, 2, 5, 20, 100). A test that the rival would pass too moves nothing, and evidence
read from the same runs counts once in each direction. Beliefs are reported in the IPCC's likelihood words, and
confidence is GRADE's certainty rating in the IPCC's confidence words. A claim made of other claims reports the
Fréchet interval, which holds whatever their correlation. Each stated prediction is a forecast, scored by Brier's
rule against the project's base rate.

Usefulness and prices are terms of [Fulfillment Priority Logic](https://github.com/fulfilium/fulfillment-priority-logic)
(FPL), the language of power means that turns several requirements, each met to a degree in [0, 1], into one score.
Dialectic builds them with the term crates of [Prodrome](https://github.com/fulfilium/prodrome) and reads them with
Prodrome's evaluator, so that a Prodrome store can hold them unchanged. The design, its worked example and its sources
are in [`docs/design.typ`](docs/design.typ).

## Use

A tree is a TOML file of claims, their evidence and a goal; [`examples/heat_pump.toml`](examples/heat_pump.toml) is a
worked example, and the module documentation of `core/src/read.rs` lists every field.

```console
$ nix run . -- show examples/heat_pump.toml
claim                belief           likelihood              next cell  cells  confidence  usefulness  grade
few_real_days        0.429            about as likely as not  0.543      1/1    very low    0.400       low -imprecision
saves_energy         0.632            about as likely as not  0.411      1/3    medium      0.300       high -indirectness
trains_in_an_hour    0.400            about as likely as not  0.400      0/1    very low    0.300       low -imprecision
worth_it             [0.000, 0.400]   -                       -          -      very low    0.000       all of saves_energy, trains_in_an_hour, few_real_days, unmarked
goal: Least(terms=(Ref(todo='saves_energy'), Ref(todo='trains_in_an_hour'), Ref(todo='few_real_days')))
goal at the expected deliveries: 0.300
```

The energy claim started at 0.3. A registered prediction against a rival (a lower set point) and a study from another
climate raised it to 0.632; a second prediction that the rival would also pass moved nothing. Its generality is lower
than its belief, because only one of its three climates was tested. `dialectic tests` lists the open predictions, most
urgent first, and `dialectic score` prints each registrant's Brier score beside the base rate's.
[`examples/heat_pump.out`](examples/heat_pump.out) holds all three outputs.

## Build

`nix develop` gives the Rust toolchain and Typst, `nix build` builds the command line, and `nix flake check` runs the
tests, the format and lint checks, and compiles the design note. Without Nix, `cargo test` and `cargo run -p
dialectic-cli -- show examples/heat_pump.toml` work with a recent stable Rust.

The library is `core/` (the crate `dialectic`) and the command line is `cli/`. Dialectic is released under the MIT
licence.
