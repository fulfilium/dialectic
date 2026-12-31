// The page under one thumb, over the worked example, in a browser of a phone's size: from the list to a claim, to a piece
// of its evidence, and back. `page/flake.nix` puts Prosopon's harness beside this file and runs it on the built page.

import assert from "node:assert/strict"

import { serveSite, suite } from "../harness/harness"

const site = process.env["DIALECTIC_PAGE"]
if (site === undefined) throw new Error("DIALECTIC_PAGE names the built page")
const address = await serveSite(site)
const { page, scene } = await suite("journey")

const scrolled = (): Promise<number> => page.evaluate(`Math.round(document.scrollingElement.scrollTop)`)
const titled = (words: string): Promise<void> => page.waitFor(`document.querySelector("h1")?.textContent === ${JSON.stringify(words)}`)

// Set, and not dragged: how far a page runs on after a finger lifts depends on the machine's load.
const scroll = async (to: number): Promise<void> => {
  await page.evaluate(`scrollTo(0, ${to})`)
  await page.scrollSettled()
  assert.equal(await scrolled(), to, "the page is long enough to scroll there")
}

// The page drops a press on what has moved or come in the last half second. A tap that follows such a change waits as long.
const newHere = (): Promise<void> => new Promise((done) => setTimeout(done, 500))

// Taps the link of this class that leads to `hash`, where it stands under the thumb, and answers its words.
const tap = async (kind: "prosopon-item-open" | "prosopon-button", hash: string): Promise<string> => {
  const [x, y, words] = await page.evaluate<[number, number, string]>(`(() => {
    const link = document.querySelector('.${kind}[href="${hash}"]')
    const { x, y, width, height } = link.getBoundingClientRect()
    return [x + width / 2, y + height / 2, link.textContent]
  })()`)
  assert.ok(y > 0 && y < 844, `${hash} is in sight`)
  await page.pointer("Down", [x, y], "Finger")
  await page.pointer("Up", [x, y], "Finger")
  return words
}

scene("a tap opens a claim at once, then its evidence, and the way back leads to the list", async () => {
  await page.navigate(`${address}#claims`)
  await titled("Every claim")
  assert.equal(await page.evaluate(`document.querySelector(".prosopon-toast.prosopon-standing")`), null, "a store just read is not news")
  // From here on: each "N updates" that stands on the page, also one that goes again, and how long after each click the
  // page has another title.
  await page.evaluate(`(() => {
    window.held = []
    window.took = []
    let clicked = 0, before = ""
    const title = () => document.querySelector("h1").textContent
    addEventListener("click", () => { clicked = performance.now(); before = title() }, true)
    new MutationObserver(() => {
      document.querySelectorAll(".prosopon-toast.prosopon-standing").forEach(line => held.push(line.textContent))
      if (before !== "" && title() !== before) { took.push(performance.now() - clicked); before = "" }
    }).observe(document.body, { childList: true, subtree: true, characterData: true })
  })()`)
  // The first tap comes as soon as the link is there, so the list is scrolled without waiting for it to settle.
  await page.evaluate(`scrollTo(0, 360)`)
  assert.equal(await scrolled(), 360, "the page is long enough to scroll there")
  const claim = await tap("prosopon-item-open", "#claim.most_towns")
  await titled(claim)
  await page.scrollSettled()
  assert.equal(await scrolled(), 0, "a claim opens at its top")
  const wide = (part: string): Promise<number> => page.evaluate(`document.querySelector(".prosopon-steps ${part}").getBoundingClientRect().width`)
  assert.equal(await wide(".prosopon-course"), await wide(".prosopon-ends"), "the line of the belief spans its picture")
  await scroll(500)
  await newHere()
  await tap("prosopon-item-open", "#evidence.porto-log")
  await titled("porto-log, in porto")

  await tap("prosopon-button", "#claim.most_towns")
  await titled(claim)
  await page.scrollSettled()
  assert.equal(await scrolled(), 500, "the page's own way back shows the claim where it was left")
  await page.evaluate(`history.back()`)
  await titled("Every claim")
  await page.scrollSettled()
  assert.equal(await scrolled(), 360, "the browser's way back shows the list where it was left")
  assert.deepEqual(await page.evaluate(`held`), [], "nothing waits behind a line")
  const took = await page.evaluate<number[]>(`took`)
  assert.ok(took.length === 3 && took.every(ms => ms < 1000), `the three taps took ${took} ms`)
})

scene("the way back past another claim leads to the first page as it was left", async () => {
  await page.navigate(`${address}#`)
  await titled("What we believe")
  await scroll(200)
  await newHere()
  const first = await tap("prosopon-item-open", "#claim.saves_energy")
  await titled(first)
  await page.evaluate(`document.querySelector('.prosopon-item-open[href="#claim.few_real_days"]').scrollIntoView({ block: "center" })`)
  await page.scrollSettled()
  await newHere()
  const second = await tap("prosopon-item-open", "#claim.few_real_days")
  await titled(second)
  await page.scrollSettled()
  await tap("prosopon-button", "#")
  await titled("What we believe")
  await page.scrollSettled()
  assert.equal(await scrolled(), 200, "the first page stands where it was left")
})
