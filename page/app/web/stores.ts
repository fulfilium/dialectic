// Fetches the stores that a desk wants, each by a program of its own (`dialectic_app::Fetch`) that draws nothing.

import effects from "../prosopon/effects"
import plain from "../prosopon/plain"
import type { Program } from "../prosopon/program"

export const stores = (of: {
  readonly desk: { wanted(base: string): string; fetched(body: string): void }
  readonly Store: new (flags: string) => Program
  // Reads a file of a store, from the host that the address names.
  readonly read: effects.Ports["read"]
}) => {
  // The directory the page is served from, whose `store/` an address that names no store means.
  const base = new URL(".", location.href).href
  return (): Promise<void> =>
    Promise.all(
      (JSON.parse(of.desk.wanted(base)) as readonly object[]).map(
        wanted =>
          new Promise<void>(done => {
            const root = Object.assign(document.createElement("div"), { hidden: true })
            document.body.append(root)
            plain.mount({
              page: "store",
              root,
              make: flags => new of.Store(flags),
              flags: () => JSON.stringify(wanted),
              ports: {
                read: of.read,
                post: async (_, body) => {
                  of.desk.fetched(JSON.stringify(body))
                  done()
                  return effects.done(null)
                },
              },
            })
          }),
      ),
    ).then(() => {})
}
