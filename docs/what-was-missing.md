# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

## Prosopon

- **A press that moves the page.** A move of the address by the reader's own press is judged as somebody else's change,
  so it waits behind "2 updates". Wanted: the reader's press is the reader's own input. Nothing stands in for it.
- **A quiet way back.** `components::page` draws the way back as a filled button beside the title, and a claim's title is
  a sentence, which it squeezes into half the width. Wanted: a way back lighter than the title, above it or small enough
  to leave it the width. Nothing stands in for it.
- **A line that steps.** The catalogue has no chart. Wanted: a line over time that is level between events and steps at
  each, with named bands of the scale at its side, a label at both ends, and a sentence for a reader who does not see
  it. `page/src/chart.rs` and the rules under `.chart` in `page/web/index.html` stand in for it, and they go when it lands.
- **A length that a view chooses.** A view can write no style, so the picture writes a whole percent as two digits in
  `data-p`, and twenty rules of the stylesheet read them. Wanted: an attribute that holds a share from 0 to 1, for such a part.
