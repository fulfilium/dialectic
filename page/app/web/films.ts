// The page of a micropaper shows a film, which is a file beside the page: `things/SHA256`. A desktop gives a page's program
// a door that says which paths are its own, and a film loads from no other (`prosopon/film.ts`).

import type desktop from "../prosopon/desktop"
import painter from "../prosopon/painter"

const door: painter.Door = { ...painter.PLAIN, owns: path => /^things\/[0-9a-f]{64}$/.test(path) }

// A page of the application, whose films load. `desktop.Page` does not type a door, though the desktop hands every field
// of a page to `plain.mount`, which takes one (`docs/what-was-missing.md`).
export const filmed = (Page: desktop.Page["Page"]) => {
  const page = { Page, door }
  return page
}
