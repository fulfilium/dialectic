// The page under one thumb, over the worked example, in a browser of a phone's size: from the list to a claim, to a piece
// of its evidence, and back. `page/flake.nix` puts Prosopon's harness beside this file and runs it on the built page.

import assert from "node:assert/strict"

import { serveSite, suite } from "../harness/harness"

const site = process.env["DIALECTIC_PAGE"]
if (site === undefined) throw new Error("DIALECTIC_PAGE names the built page")
const address = await serveSite(site)
const { page, scene } = await suite("journey")

const titled = (words: string): Promise<void> => page.waitFor(`document.querySelector("h1")?.textContent === ${JSON.stringify(words)}`)

// Taps the row that leads to `hash`, where it stands under the thumb, and answers its first line.
const tap = async (hash: string): Promise<string> => {
  const [x, y, words] = await page.evaluate<[number, number, string]>(`(() => {
    const row = document.querySelector('.item-open[href="${hash}"]')
    const { x, y, width, height } = row.getBoundingClientRect()
    return [x + width / 2, y + height / 2, row.textContent]
  })()`)
  assert.ok(y > 0 && y < 844, `${hash} is in sight`)
  await page.pointer("Down", [x, y], "Finger")
  await page.pointer("Up", [x, y], "Finger")
  return words
}

scene("a tap opens a claim at once, then its evidence, and the way back leads to the list", async () => {
  await page.navigate(`${address}#claims`)
  await titled("Every claim")
  // From here on: each "N updates" that stands on the page, also one that goes again, and how long after each click the
  // page has another title.
  await page.evaluate(`(() => {
    window.held = []
    window.took = []
    let clicked = 0, before = ""
    const title = () => document.querySelector("h1").textContent
    addEventListener("click", () => { clicked = performance.now(); before = title() }, true)
    new MutationObserver(() => {
      document.querySelectorAll(".toast.standing").forEach(line => held.push(line.textContent))
      if (before !== "" && title() !== before) { took.push(performance.now() - clicked); before = "" }
    }).observe(document.body, { childList: true, subtree: true, characterData: true })
  })()`)
  await page.drag([[195, 700], [195, 500], [195, 300]], "Finger")
  await page.scrollSettled()
  assert.ok(await page.evaluate(`document.scrollingElement.scrollTop > 0`), "the list is longer than the phone, and it scrolled")

  const claim = await tap("#claim.most_towns")
  await titled(claim)
  const wide = (part: string): Promise<number> => page.evaluate(`document.querySelector(".chart ${part}").getBoundingClientRect().width`)
  assert.equal(await wide(".course"), await wide(".ends"), "the line of the belief spans its picture")
  await tap("#evidence.porto-log")
  await titled("porto-log, in porto")

  await page.evaluate(`history.back()`)
  await titled(claim)
  await page.evaluate(`history.back()`)
  await titled("Every claim")
  assert.deepEqual(await page.evaluate(`held`), [], "nothing waits behind a line")
  const took = await page.evaluate<number[]>(`took`)
  assert.ok(took.length === 2 && took.every(ms => ms < 1000), `the two taps took ${took} ms`)
})
