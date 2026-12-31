# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

- **A fold that the browser holds open or shut.** We wanted to give the catalogue a number and the rows behind it, with no state in the page. `components::Disclosure` and `Rows::first` need the page to hold the `Fold` and to hear a `Press`, and the address is the page's whole state. We write `viewtree::kit::disclosure`, a `<details>`.
- **The look of that fold.** We wanted to write no style rule. `components.css` styles the header of a `Disclosure` and no `summary`, so `page/web/index.html` gives the `summary` a pointer and the height that a thumb needs.
- **A tap right after a way back.** A person taps a claim, comes back, and taps another claim at once. They expect the second tap to count, because the list is where they left it and they have read it. `stay.ts` drops that tap for half a second, as for anything that has just come. The page has no say in this. The smallest change that would serve is in the library: when a way back shows a page where it was left, it does not count what that page holds as new, as it already does for the first drawing.
