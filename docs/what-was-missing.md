# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

- **A fold that the browser holds open or shut.** We wanted to give the catalogue a number and the rows behind it, with no state in the page. `components::Disclosure` and `Rows::first` need the page to hold the `Fold` and to hear a `Press`, and the address is the page's whole state. We write `viewtree::kit::disclosure`, a `<details>`.
- **The look of that fold.** We wanted to write no style rule. `components.css` styles the header of a `Disclosure` and no `summary`, so `page/web/index.html` gives the `summary` a pointer and the height that a thumb needs.
