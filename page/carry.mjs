// Writes the built page PAGE into the new directory OUT with the store STORE inside its HTML, where `app/web/stores.ts` reads it,
// and with the films that stand beside the store, in `things`.
//
//   node carry.mjs PAGE STORE OUT

import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs"
import { dirname, join } from "node:path"

const [page, store, out] = process.argv.slice(2)
const names = readdirSync(`${store}/objects`).filter(name => name.endsWith(".py"))
const files = Object.fromEntries(names.map(name => [`store/objects/${name}`, readFileSync(`${store}/objects/${name}`, "utf8")]))
files["store/index.json"] = JSON.stringify(names.map(name => name.slice(0, -".py".length)))

mkdirSync(out)
const things = join(dirname(store), "things")
if (existsSync(things)) cpSync(things, `${out}/things`, { recursive: true })
for (const name of ["main.js", "page.js", "page_bg.wasm", "tokens.css", "components.css"]) copyFileSync(`${page}/${name}`, `${out}/${name}`)
// A `<` in a record would end the element, so each is written as JSON's escape of it.
const carried = `<script type="application/json" id="carried">${JSON.stringify(files).replaceAll("<", "\\u003c")}</script>`
const script = '<script type="module"'
writeFileSync(`${out}/index.html`, readFileSync(`${page}/index.html`, "utf8").replace(script, () => `${carried}\n${script}`))
console.log(`${names.length} objects carried in ${out}/index.html`)
