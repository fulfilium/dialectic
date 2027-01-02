// The page: the desk alone on a desktop of windows (`prosopon/desktop.ts`), over the desk of `page/src`.

import desktop from "../prosopon/desktop"
import { filmed } from "./films"
import looks from "./looks"
import { stores } from "./stores"
import init, { DialecticBar, DialecticDesk, DialecticPage, DialecticStore, running_kept } from "./page.js"

await init({ module_or_path: new URL("./page_bg.wasm", import.meta.url) }).catch((e: unknown) => {
  document.body.textContent = `This page could not start: ${String(e)}`
  throw e
})

const key = looks.key()
const mounted = await desktop.mount<null, DialecticDesk>({
  Door: DialecticDesk,
  Bar: DialecticBar,
  running_kept,
  key,
  fragments: desktop.fragments.path,
  wants: stores(DialecticStore),
  page: () => filmed(DialecticPage),
})
looks.shared(key, mounted)
