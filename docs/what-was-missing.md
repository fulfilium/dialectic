# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

## Prosopon

- **An old place stands where it was, also when the next one was scrolled.** When the reader goes back in the browser from a
  claim whose page they scrolled, the list can stand at another line than they left it at: in the example, on a phone, a list
  left at 300 stood at 526 after `most_towns` was scrolled to 700. Wanted: the browser's way back shows a place where the
  reader left it, whatever they did after. Nothing stands in for it. The button that leads back from a claim is a link, so it
  opens the page before from the top.
- **A quiet way back.** `components::page` draws the way back as a filled button beside the title, and a claim's title is
  a sentence, which it squeezes into half the width. Wanted: a way back lighter than the title, above it or small enough
  to leave it the width. Nothing stands in for it.
- **A line that steps.** The catalogue has no chart. Wanted: a line over time that is level between events and steps at
  each, with named bands of the scale at its side, a label at both ends, and a sentence for a reader who does not see
  it. `page/src/chart.rs` and the rules under `.chart` in `page/web/index.html` stand in for it, and they go when it lands.
