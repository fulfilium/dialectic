# dialectic

Dialectic is a tool for keeping science as data. A research project writes down its questions, the claims that
would answer them, the predictions it registers before each experiment, and the runs that test them. Dialectic
composes these into one number per claim, its *surety*: how fully the claim is established within the scope where
it was measured. It then turns the numbers around and asks which experiment could change the answer to a question
most.

The numbers are composed with [Fulfillment Priority Logic](https://github.com/fulfilium/fulfillment-priority-logic)
(FPL), the language of power means that turns several requirements, each met to a degree in [0, 1], into one score.
A question is a formula over claims. A claim that needs all of its parts to hold is an "and" of them, and a claim
that holds when any one of several mechanisms works is an "or". A failed prediction is a "not", so it caps the claim
it bears on instead of being averaged away by the runs that agreed. The FPL package computes every number, so the
arithmetic is written once.

The records live in [Prodrome](https://github.com/fulfilium/prodrome) stores. Prodrome keeps an immutable history of
events named by their hashes, reads it at any instant, and keeps an untrusted writer's events as claims beside the
confirmed reading. So every belief a project held stays readable, a prediction's object shows that it existed before
its run, and an agent's suggestion takes effect only when a person binds it.

The project is at the design stage. [`docs/design.typ`](docs/design.typ) is the design note: what a surety should
mean, how scopes and failures compose, how the value of an experiment is computed, and what Prodrome needs for it.
Its worked examples are invented. `src/dialectic/tree.py` is a small prototype that reads a claim tree from TOML and
computes each claim's surety:

```console
$ uv run python -m dialectic examples/heat_pump.toml
0.400  question
0.500  saves_energy
0.400  trains_in_an_hour
0.600  few_real_days
0.600  mechanism
0.600  preheats
0.600  cycles_less
```

The question rests on three claims and reads as its weakest one, the claim that training takes under an hour. The
failed prediction caps `saves_energy` at 0.5, although both climates' runs agree at 0.8. The two mechanisms rest on
the same run, so their "or" is 0.6, the surety of that one run, and not more.

Build the note with `typst compile docs/design.typ`, and run the tests with `uv run pytest`.
