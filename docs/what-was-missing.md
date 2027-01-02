# What was missing

The shapes that dialectic wants from the libraries it is written with, each with what stands in for it here until then.
An entry goes when its library has the shape and dialectic has taken it.

- **A program that reads a store for another.** We wanted to fetch a store once and hand it to the pages. A reading of
  `prosopon-store` asks with effects whose POST carries rows and nothing else, so `dialectic_app::Fetch` turns each into
  an effect of its own to post what came.
- **A store in one request.** We wanted to open a store of 3,000 runs in the page. `prosopon-store` makes one request for each
  object, so a store of 5,570 objects takes 4.5 seconds, and it refuses one of more than 20,000. `page/carry.mjs` puts the
  objects into the document, which makes the requests cheap and leaves the limit. We would take a file beside the store that
  holds all of its objects.
- **A curve.** A finding needs a number drawn against another, such as energy against hours of training. `components::steps`
  draws a share over time. Until there is a part, a finding shows no curve (`docs/findings-and-results.md`).
- **A picture in a file.** A finding may want to show a picture that a run drew. `components` has a film and no image. Until
  there is a part, no picture file is in the schema: the store holds films alone (`docs/findings-and-results.md`).
- **A long word where a film did not load.** The words that stand in place of a film hold its SHA-256. `components.css` gives
  `.film-refused` no `overflow-wrap`, so one word of 64 digits widens the text past a phone's screen and both sides are cut
  off. We write the digits in groups of eight.
- **A desktop whose pages have files.** A film loads only from a path that the page's door owns. `desktop.mount` types a page
  as its program, its ports, its device and what it hears, and no door, though it passes all of them to `plain.mount`. We
  give the door in a constant, which TypeScript lets through. A typed `door` on `desktop.Page` would keep that promise.
- **A refused arrow in the line.** At 412 px with a keyboard, ↑ at the first claim stacks the arrow, its key and "First"
  in the line at the bottom, which is too low for three, so the words are cut off.
- **A row that opens a window.** A row that names another claim opens it in a window of its own. It is drawn as any row,
  with `›`, where the desktop marks a mention with `↗`. `components::item` has no such mark.
- **A whole name that ends with dots.** The name of the page in focus stands over its window. Where it is longer than the
  window is wide, the row of names scrolls, and the name ends in the middle of a letter with no dots. We cut a title after
  30 letters at most (`words::short`), which is too early on a wide window.
- **A home that starts applications and lists nothing in them.** `components::Panel` has the name alone, which the bar on a phone
  leaves out, or things with a count. We give things that are none, and an empty count where nothing waits for the person.
- **A page that goes to its top.** After "I have seen these" the first page is another page, and a person wants to read it
  from its title. `viewtree::Scroll` goes to a field or to the end, and not to the top, so the page stays where it was.
- **Two ends that are named on a scale.** An open test leaves a belief at one of two places. `Places` draws both as the same
  line (`Sign::Against`), so the row says in words which is the no and which is the yes.
- **A tap right after a way up.** On a phone, a person opens a claim, goes up with `‹`, and taps another claim at once.
  They expect the second tap to count, because the list is where they left it and they have read it. `stay.ts` drops that
  tap for half a second, as for anything that has just come. The page has no say in this. The smallest change that would
  serve is in the library: a page that comes back as it was left does not count what it holds as new.
