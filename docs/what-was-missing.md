# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

- **The host of a desktop of windows.** We wanted to give Prosopon a desk and a program for each page, and no more.
  `prosopon/tiles.ts` places the windows, and the glue around it (mounting each page, the line at the bottom, the address
  in the fragment) is in Prosopon's example, `web/src/tiles/desktop.ts`, which a program outside it cannot take. We write
  `page/app/web/desktop.ts`.
- **The styles of a desktop.** We wanted to link the library's style sheets and write no rule. The bar at the foot
  (`#bar`) and the message of a page that did not load (`.unloaded`) have their rules in Prosopon's example page, and
  `tiles.ts` leaves a page on its way out without a place for a moment, which the browser then measures whole. Each
  program copies these rules into its `index.html`.
- **A desk's exports.** We wanted to write a desk and have the browser call it. Prosopon's example writes the methods of
  each desk by hand with a macro of its own. We write `dialectic_app::door!`.
- **The line at the bottom as a program.** `tileshost` gives a `Standing` and `components` draws it, and the program that
  holds them is each program's to write. We write `dialectic_app::Bar`, which has no Home.
- **A name over a window that changes.** A store is read after the page opens, and a window of a claim is then called by
  the claim's sentence where it was called by its name. `tiles.ts` writes a window's names again only when the pages in
  them change. We fetch the stores before the first drawing, and load the document again for a store that a later address
  names.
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
