// The program's wasm module, copied beside the bundle by the build.

import type { Program } from "../prosopon/program"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** `ScreenLeaf`: the application whose page it is. */
export type Leaf = { readonly type: "Notes" | "Dialectic"; readonly leaf: null }

export function running_kept(asked: string): string

/** The handle on the notebook's desk, as `prosopon/desktop.ts` calls it. */
export class NotesDesk {
  constructor(kept: string | undefined, address: string)
  /** A `tileshost::Question` in, its answer out. */
  ask(question: string): string
  /** `dialectic_app::wanted` of the stores the desk wants. */
  wanted(base: string): string
}

export const NotesPage: new (flags: string) => Program
export const ClaimsPage: new (flags: string) => Program
export const ClaimsStore: new (flags: string) => Program
export const BarPage: new (flags: string) => Program
