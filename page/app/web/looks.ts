// What the person has seen (`dialectic_app::Looks`), which the device keeps as a set that only grows. Each tab holds a set of
// its own, so one that hears that another has kept its set takes it in, and no tab writes over what another one kept.

import type desktop from "../prosopon/desktop"
import type { Question } from "../wire/generated/tileshost"

namespace looks {
  // Where this page's set stands: a host may serve the desks of several projects, each in a directory of its own.
  export const key = (): string => `dialectic ${new URL(".", location.href).pathname}`

  // Takes in the looks that other tabs keep under `key` from now on.
  export const shared = (key: string, { door, changed }: Pick<desktop.Desktop<unknown, desktop.Door>, "door" | "changed">): void =>
    addEventListener("storage", e => {
      if (e.key !== key || e.newValue === null) return
      const posted = { type: "Kept", looks: JSON.parse(e.newValue) }
      door.ask(JSON.stringify({ type: "Posted", posted } satisfies Question<never, unknown>))
      changed()
    })
}

export default looks
