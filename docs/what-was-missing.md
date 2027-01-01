# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

- **A program that reads a store for another.** We wanted to fetch a store once and hand it to the pages. A reading of
  `prosopon-store` asks with effects whose POST carries rows and nothing else, so `dialectic_app::Fetch` turns each into
  an effect of its own to post what came.
- **A refused arrow in the line.** At 412 px with a keyboard, ↑ at the first claim stacks the arrow, its key and "First"
  in the line at the bottom, which is too low for three, so the words are cut off.
- **A row that opens a window.** A row that names another claim opens it in a window of its own. It is drawn as any row,
  with `›`, where the desktop marks a mention with `↗`. `components::item` has no such mark.
- **A fold that the browser holds open or shut.** We wanted to give the catalogue a number and the rows behind it, with no
  state in the page. `components::Disclosure` and `Rows::first` need the page to hold the `Fold` and to hear a `Press`,
  and the address is the page's whole state. We write `viewtree::kit::disclosure`, a `<details>`.
- **The look of that fold.** We wanted to write no style rule. `components.css` styles the header of a `Disclosure` and no
  `summary`, so `page/web/index.html` gives the `summary` a pointer and the height that a thumb needs. A program that takes
  the application writes the same rule, or has the browser's own.
- **A tap right after a way up.** On a phone, a person opens a claim, goes up with `‹`, and taps another claim at once.
  They expect the second tap to count, because the list is where they left it and they have read it. `stay.ts` drops that
  tap for half a second, as for anything that has just come. The page has no say in this. The smallest change that would
  serve is in the library: a page that comes back as it was left does not count what it holds as new.
