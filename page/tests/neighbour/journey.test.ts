// Another program's page with the claims beside it, in a browser of a phone's size and of a screen's: pressing the name of
// a belief in the text opens the claim in a window of its own, and the text stays in view. `page/flake.nix` puts
// Prosopon's harness beside this file and runs it on the built page.

import assert from "node:assert/strict"

import { serveSite, suite } from "../harness/harness"

const site = process.env["NEIGHBOUR_PAGE"]
if (site === undefined) throw new Error("NEIGHBOUR_PAGE names the built page")
const address = await serveSite(site)
const { page, scene } = await suite("neighbour")

const CLAIM = "Fewer than thirty days in the real house are enough"
const NAME = "Fewer than thirty days in the…"
const NAMED = `document.querySelector('.prosopon-tile a[href="#dialectic/beliefs/few_real_days"]')`

// Whether the heading `title` is on the screen, inside its window.
const inView = (title: string): Promise<boolean> =>
  page.evaluate(`(() => {
    const h = [...document.querySelectorAll("h1")].find(h => h.textContent === ${JSON.stringify(title)})
    if (h === undefined) return false
    const { top, bottom } = h.getBoundingClientRect()
    return top >= 0 && bottom <= innerHeight
  })()`)

for (const [width, height] of [[412, 870], [1440, 900]] as const) {
  scene(`a belief named in a text opens beside it at ${width} px`, async () => {
    await page.viewport(width, height)
    await page.navigate("about:blank")
    await page.navigate(address)
    // The store is read before the first window is drawn, so the link already says what is behind it.
    await page.waitFor(`${NAMED} !== null && document.body.textContent.includes(${JSON.stringify(CLAIM)})`)
    // The page drops a press on what has come in the last half second.
    await new Promise((done) => setTimeout(done, 500))
    const [x, y] = await page.evaluate<[number, number]>(`(() => {
      const { x, y, width, height } = ${NAMED}.getBoundingClientRect()
      return [x + width / 2, y + height / 2]
    })()`)
    await page.pointer("Down", [x, y], "Finger")
    await page.pointer("Up", [x, y], "Finger")
    await page.waitFor(`document.querySelectorAll(".prosopon-names").length === 2`)
    await page.waitFor(`document.querySelector(".prosopon-names [aria-current]")?.textContent === ${JSON.stringify(NAME)}`)
    await page.scrollSettled()
    assert.ok(await inView("Field notes"), "the text stays in view")
    assert.ok(await inView(CLAIM), "the claim is in view")
    await page.screenshot(`${process.env["PROSOPON_E2E_SHOTS"]}/beside-${width}.png`)
  })
}
