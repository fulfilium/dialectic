// The page under one thumb, over the worked example, in a browser of a phone's size: from the list to a claim in its
// window, to a piece of its evidence, up again and back; from the picture of a micropaper's finding to the claim behind it
// in three presses; and from what is new to nothing new. `page/flake.nix` puts Prosopon's harness beside this file and
// runs it on the built page.

import assert from "node:assert/strict"

import { serveSite, suite } from "../harness/harness"

const site = process.env["DIALECTIC_PAGE"]
if (site === undefined) throw new Error("DIALECTIC_PAGE names the built page")
const address = await serveSite(site)
const { page, tab, scene } = await suite("journey")

// The name of the page in focus, over its window.
const focused = (words: string): Promise<void> =>
  page.waitFor(`document.querySelector(".prosopon-names [aria-current]")?.textContent === ${JSON.stringify(words)}`)

// The page whose title is `title`. Its window has its name a moment before the page is drawn in it.
const drawn = (title: string): Promise<void> =>
  page.waitFor(`[...document.querySelectorAll("h1")].some(h => h.textContent === ${JSON.stringify(title)})`)

// What scrolls the page whose title is `title`: its tile where windows share the screen, else the document.
const scroller = (title: string): string =>
  `(() => {
    const h = [...document.querySelectorAll("h1")].find(h => h.textContent === ${JSON.stringify(title)})
    const tile = h.closest(".prosopon-tile")
    return tile.scrollHeight > tile.clientHeight && getComputedStyle(tile).overflowY !== "visible" ? tile : document.scrollingElement
  })()`

// The page drops a press on what has moved or come in the last half second. A tap that follows such a change waits as long.
const newHere = (): Promise<void> => new Promise((done) => setTimeout(done, 500))

// Taps the first link or button that `finder` finds, where it stands under the thumb once it is scrolled into sight.
const tap = async (finder: string): Promise<void> => {
  await page.waitFor(`${finder} !== undefined && ${finder} !== null`)
  await page.evaluate(`${finder}.scrollIntoView({ block: "center" })`)
  await page.scrollSettled()
  await newHere()
  const [x, y] = await page.evaluate<[number, number]>(`(() => {
    const { x, y, width, height } = ${finder}.getBoundingClientRect()
    return [x + width / 2, y + height / 2]
  })()`)
  await page.pointer("Down", [x, y], "Finger")
  await page.pointer("Up", [x, y], "Finger")
}
const link = (href: string): string => `document.querySelector('.prosopon-item-open[href="${href}"]')`
const up = `document.querySelector("#bar button")`

const CLAIM = "The controller saves energy in most of the customers' towns"
const KEPT = "The learned controller uses less energy than the stock thermostat at equal comfort"

// The name over a window is its page's title, cut short with dots.
const short = (title: string): string => {
  const words = title.split(" ")
  while (words.join(" ").length >= 30) words.pop()
  return title.length <= 30 ? title : `${words.join(" ")}…`
}

scene("a tap opens a claim in its window, then its evidence, and the way up and the way back lead to the list", async () => {
  await page.navigate(`${address}#beliefs`)
  await focused("Beliefs")
  await drawn("Beliefs")
  await page.evaluate(`${scroller("Beliefs")}.scrollTop = 200`)
  await tap(link("#beliefs/most_towns"))
  await focused(short(CLAIM))
  await drawn(CLAIM)
  await tap(link("#beliefs/most_towns/porto-log"))
  await focused("porto-log, in porto")
  // The way up goes back in the history, so one more step back is the list.
  await tap(up)
  await focused(short(CLAIM))
  await page.evaluate(`history.back()`)
  await focused("Beliefs")
  await drawn("Beliefs")
  assert.ok(await page.evaluate<number>(`${scroller("Beliefs")}.scrollTop`) > 0, "the list is where it was left")
})

scene("an address that was kept opens its claim, with the list behind it", async () => {
  await page.navigate("about:blank")
  await page.navigate(`${address}#beliefs/saves_energy?at=2026-09-11T00:00:00`)
  await focused(short(KEPT))
  await tap(up)
  await focused("Beliefs")
})

scene("a press on a finding's bar reaches its claim in three presses", async () => {
  await page.navigate("about:blank")
  await page.navigate(address)
  await drawn("New to you")
  await tap(link("#micropapers/controller_saves"))
  await focused("The controller saves a seventh")
  await drawn("The controller saves a seventh")
  // The bar of the learned controller, then the prediction its run tested, then the claim that prediction bears on.
  await tap(link("#runs/mild-1"))
  await drawn("Run mild-1")
  await tap(link("#beliefs/saves_energy/A"))
  await focused("A, in mild")
  await tap(link("#beliefs/saves_energy"))
  await focused(short(KEPT))
})

const SEEN = `[...document.querySelectorAll("button")].find(b => b.textContent === "I have seen these")`

scene("what was seen stays seen, in another tab and after the page is loaded again, until the person takes it back", async () => {
  const other = await tab()
  await other.navigate(address)
  await other.waitFor(`${SEEN} !== undefined`)
  await page.navigate("about:blank")
  await page.navigate(address)
  await drawn("New to you")
  // Opening a micropaper marks nothing.
  await tap(link("#micropapers/controller_saves"))
  await focused("The controller saves a seventh")
  await page.evaluate(`history.back()`)
  await focused("Today")
  await tap(SEEN)
  await drawn("Nothing new")
  await other.waitFor(`document.querySelector("h1").textContent === "Nothing new"`)
  await page.navigate("about:blank")
  await page.navigate(address)
  await drawn("Nothing new")
  // A press that was a slip is taken back, here and in the other tab.
  await tap(`[...document.querySelectorAll("button")].find(b => b.textContent === "Show them as new again")`)
  await drawn("New to you")
  await other.waitFor(`document.querySelector("h1").textContent === "New to you"`)
})

scene("a word finds a micropaper", async () => {
  await page.navigate("about:blank")
  await page.navigate(`${address}#micropapers`)
  await drawn("Micropapers")
  await newHere()
  await page.type("#view input", "35 db")
  await page.waitFor(`document.querySelectorAll("#view .prosopon-tile:has(input) .prosopon-item-open").length === 1`)
})
