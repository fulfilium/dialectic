# dialectic

Dialectic is a tool for keeping science as data. A research project writes down its questions, the claims that
would answer them, the predictions it registers before each experiment, and the runs and papers that bear on them.
From these records dialectic computes three things for each claim: a *belief* (the probability that the claim is true
within its scope), a *confidence* (how much evidence, and how good, stands behind that belief), and a *usefulness*
(how much the claim matters to the question). It then asks which experiment could teach the most about what matters.

Belief and confidence follow practice that large communities already use: the IPCC's two scales of likelihood and
confidence, GRADE's certainty ratings, the Analysis of Competing Hypotheses, and scored forecasting. A claim's prior
is recorded with who set it and why. Each prediction names the rival explanation it tests against and states, before
the run, how likely it is to hold under the claim and under the rival. The outcome then updates the belief by Bayes'
rule, and a test that the rival would pass too moves nothing. Evidence from the same runs counts once.

Usefulness and urgency are composed with [Fulfillment Priority Logic](https://github.com/fulfilium/fulfillment-priority-logic)
(FPL), the language of power means that turns several requirements, each met to a degree in [0, 1], into one score.
A question's goal is an FPL formula over what its claims deliver if they hold. The price of an experiment is the
usefulness of the claim it tests times how far it is expected to move the belief.

The records will live in [Prodrome](https://github.com/fulfilium/prodrome) stores. Prodrome keeps an immutable
history of events named by their hashes, reads it at any instant, and keeps an untrusted writer's events as claims
beside the confirmed reading. So every belief a project held stays readable, a prediction's object shows that it
existed before its run, and an agent's suggestion takes effect only when a person binds it.

The project is at the design stage. [`docs/design.typ`](docs/design.typ) is the design note, with invented worked
examples and its sources. `src/dialectic` is a small prototype that reads claims and a goal from TOML:

```console
$ uv run python -m dialectic examples/heat_pump.toml
belief  likelihood              generality  cells  usefulness  claim
0.632   about as likely as not  0.411       3      0.400       saves_energy
0.400   about as likely as not  0.400       2      0.420       trains_in_an_hour
0.600   about as likely as not  0.600       2      0.400       few_real_days
goal, at the expected deliveries: 0.400
```

The energy claim started at 0.3. One registered prediction against a rival (a lower set point) and one study from
another climate raised it to 0.632; a second prediction that the rival would also pass moved nothing. Its generality,
the belief that it holds in the next climate of its scope, is lower, because only one climate was tested. The goal
needs all three claims, so it reads as the weakest expected delivery.

Build the note with `typst compile docs/design.typ`, and run the tests with `uv run pytest`.
