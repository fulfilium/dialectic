// The trial's page: Prosopon's desktop of windows over one of two projects, which the address names, and the pictures that
// the program draws as markup (`src/draw.rs`).

import desktop from "../prosopon/desktop"
import type host from "../prosopon/host"
import painter from "../prosopon/painter"
import init, { InventedDesk, RealDesk, TrialBar, TrialPage, running_kept } from "./trial.js"

// A picture is its own markup, so one with other markup is another picture.
const pictures: host.Parts = {
  draw: (_, markup, shows) => {
    const box = Object.assign(document.createElement("div"), { className: "picture", innerHTML: markup })
    if (shows !== "") (box.role = "img"), (box.ariaLabel = shows)
    return box
  },
  refresh: () => true,
  gone: () => {},
}
// What the page itself has: its films, and the address of its other project.
const own = { ...painter.PLAIN, owns: (path: string) => /^(papers\/[\w-]+\/media\/[\w.-]+|\?(invented)?)$/.test(path) }

await init({ module_or_path: new URL("./trial_bg.wasm", import.meta.url) })
const [Door, key] = location.search === "?invented" ? ([InventedDesk, "trial-invented"] as const) : ([RealDesk, "trial-real"] as const)
await desktop.mount<unknown>({
  Door,
  Bar: TrialBar,
  running_kept,
  key,
  fragments: desktop.fragments.path,
  page: () => ({ Page: TrialPage, parts: pictures, door: own }),
})
