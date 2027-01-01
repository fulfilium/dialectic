// A desktop of windows in a browser, for a program that has the claims on it: Prosopon's host (`prosopon/tiles.ts`) over
// the program's desk, each page a program in an element of its own, and the line at the bottom in `#bar`. The desktop's
// address is the URL's fragment and nothing is kept on the device. Prosopon writes this glue in its example and not in
// its library (`docs/what-was-missing.md`).

import effects from "../prosopon/effects"
import type host from "../prosopon/host"
import plain from "../prosopon/plain"
import type { Program } from "../prosopon/program"
import tiles from "../prosopon/tiles"

// The desktop's address begins with a `/`, which the fragment leaves out: `#claim.warm` is `/claim.warm`.
export const address = (hash: string): string => `/${hash.slice(1)}`
export const url = (address: string): string => `#${address.slice(1)}`

// What the browser calls on the program's desk, as `dialectic_app::door!` exports it.
export type Desk = {
  arrives(address: string, before: string | undefined, front: string): string
  room(w: number, h: number, stands: string): void
  pressed(press: string): string
  followed(from: string, written: string): string
  touched(touch: string): string
  drawing(): string
  name(address: string): string
  around(address: string): string
  standing(): string
  wanted(base: string): string
  fetched(body: string): void
}

// The program of the page at `address`, and what it is told. `around` is also what it is told when it opens.
export type Page = {
  readonly Page: new (flags: string) => Program
  readonly flags: () => unknown
  readonly around: () => object
} & Pick<plain.Spec<host.Input, never>, "ports">

export const desktop = async <L>(of: {
  readonly desk: Desk
  readonly running_kept: (asked: string) => string
  readonly Bar: new (flags: string) => Program
  readonly program: (leaf: L, address: string) => Page
  // Fetches the stores that the desk wants, and resolves when each has answered (`stores.ts`).
  readonly stores: () => Promise<void>
}): Promise<void> => {
  const { desk } = of
  const view = document.getElementById("view")
  const layers = document.getElementById("layers")
  const line = document.getElementById("bar")
  if (view === null || layers === null || line === null) throw new Error("the page has no #view, #layers or #bar")

  // The windows were drawn again, or a store was read: each page reads what is around it again.
  const heard = new Set<() => void>()
  const hear = (moved: () => void): (() => void) => (heard.add(moved), () => heard.delete(moved))
  // A store that a later address names is read by a new document: the address holds every window, and a window's name
  // is written when it is drawn, so it would keep the name it had before its store was read.
  let started = false
  const changed = (): void => {
    if (started && desk.wanted(new URL(".", location.href).href) !== "[]") return location.reload()
    heard.forEach(moved => moved())
  }

  const page = (leaf: L, { box, place }: tiles.Mount<L>) => (root: HTMLElement): tiles.Mounted => {
    const body = document.createElement("div")
    root.append(body)
    const { Page, flags, around, ...rest } = of.program(leaf, place.page())
    const mounted = plain.mount({
      page: "tiles",
      root: body,
      make: flags => new Page(flags),
      flags: () => JSON.stringify(flags()),
      // A page out of view is not told: the host tells it when it comes back (`place.hear`), and it reads then.
      surroundings: {
        input: () => ({ type: "Context", ...around() }),
        hear: [place.hear, hear].map(source => (moved: () => void) => source(() => void (place.shown() === "Drawn" && moved()))),
      },
      box,
      ...rest,
    })
    return {
      destroy: () => {
        mounted.destroy()
        body.remove()
      },
    }
  }

  // What stands in the tile of a page that could not be loaded. The link leads to the page itself, which loads it again.
  const unloaded = (_: L, page: string): HTMLElement => {
    const said = Object.assign(document.createElement("div"), { className: "unloaded" })
    const text = (tag: string, words: string): HTMLElement => Object.assign(document.createElement(tag), { textContent: words })
    said.append(text("h1", desk.name(page)), text("p", "This page could not be loaded."), Object.assign(text("a", "Try again"), { href: url(page) }))
    return said
  }

  const host = tiles.install<L, tiles.Circuit<L>>(view, layers, {
    // The room first: the address is read on it. Then the stores of the pages there, so that the first drawing has the
    // windows' names.
    start: async ({ w, h, home }) => {
      desk.room(w, h, JSON.stringify(home))
      desk.arrives(address(location.hash), undefined, JSON.stringify("Windows"))
      await of.stores()
      started = true
      return {
        arrives: (address, before, front) => desk.arrives(address, before ?? undefined, JSON.stringify(front)),
        room: ({ w, h, home }) => desk.room(w, h, JSON.stringify(home)),
        pressed: press => JSON.parse(desk.pressed(JSON.stringify(press))),
        followed: (from, written) => JSON.parse(desk.followed(from, written)),
        touched: touch => JSON.parse(desk.touched(JSON.stringify(touch))),
        drawing: () => JSON.parse(desk.drawing()),
      }
    },
    moved: changed,
    kept: of.running_kept,
    load: (leaf, mount) => page(leaf, mount),
    unloaded,
    name: (_, page) => desk.name(page),
    address: () => address(location.hash),
    url,
    fragment: hash => hash.slice(1),
    words: { names: "Where this is", close: name => `Close ${name}`, line: "Resize the windows" },
  })

  // The line at the bottom: a program of its own. A press on it is the desktop's.
  plain.mount({
    page: "bar",
    root: line,
    make: flags => new of.Bar(flags),
    flags: () => desk.standing(),
    surroundings: { input: () => ({ type: "Context", ...JSON.parse(desk.standing()) }), hear: [hear] },
    ports: {
      post: async (_, body) => {
        host.press((body as { readonly press: Parameters<typeof host.press>[0] }).press)
        return effects.done(null)
      },
    },
  })

  await host.arrive(false)
  // The line was drawn before the stores were read.
  changed()
}
