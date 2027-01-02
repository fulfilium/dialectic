// The page: the claims alone on a desktop of windows (`prosopon/desktop.ts`), over the desk of `page/src`.

import desktop from "../prosopon/desktop"
import { filmed } from "./films"
import { stores } from "./stores"
import init, { DialecticBar, DialecticDesk, DialecticPage, DialecticStore, running_kept } from "./page.js"

await init({ module_or_path: new URL("./page_bg.wasm", import.meta.url) }).catch((e: unknown) => {
  document.body.textContent = `This page could not start: ${String(e)}`
  throw e
})

await desktop.mount<null, DialecticDesk>({
  Door: DialecticDesk,
  Bar: DialecticBar,
  running_kept,
  fragments: desktop.fragments.path,
  wants: stores(DialecticStore),
  page: () => filmed(DialecticPage),
})
