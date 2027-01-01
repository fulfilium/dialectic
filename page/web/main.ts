// The page: the claims alone on a desktop of windows (`app/web/desktop.ts`), over the desk of `page/src`.

import { address, desktop } from "./desktop"
import { stores } from "./stores"
import init, { DialecticBar, DialecticDesk, DialecticPage, DialecticStore, running_kept } from "./page.js"

await init({ module_or_path: new URL("./page_bg.wasm", import.meta.url) }).catch((e: unknown) => {
  document.body.textContent = `This page could not start: ${String(e)}`
  throw e
})

const desk = new DialecticDesk(address(location.hash))
await desktop<null>({
  desk,
  running_kept,
  Bar: DialecticBar,
  stores: stores({ desk, Store: DialecticStore }),
  program: (_, page) => {
    const told = (): object => JSON.parse(desk.around(page))
    return { Page: DialecticPage, flags: told, around: told }
  },
})
