# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

## Prosopon

- **A new place begins at its top, and an old one stands where it was.** A press on a link leaves the page scrolled as it
  was, so a claim tapped far down the list opens with its heading above the screen. `Input::Moved` does not say whether the
  reader pressed a link or went back, so a program cannot tell when to scroll. On the way back the browser scrolls, and a list
  that was left near its end can stand hundreds of points higher: on a phone, the example's list left at 360 stood at 79
  after a claim whose page scrolls no further than 79. Wanted: a link shows its place from the top, and the way back
  shows a place where the reader left it. Nothing stands in for it.
- **A quiet way back.** `components::page` draws the way back as a filled button beside the title, and a claim's title is
  a sentence, which it squeezes into half the width. Wanted: a way back lighter than the title, above it or small enough
  to leave it the width. Nothing stands in for it.
- **A line that steps.** The catalogue has no chart. Wanted: a line over time that is level between events and steps at
  each, with named bands of the scale at its side, a label at both ends, and a sentence for a reader who does not see
  it. `page/src/chart.rs` and the rules under `.chart` in `page/web/index.html` stand in for it, and they go when it lands.
