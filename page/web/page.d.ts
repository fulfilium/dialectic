// The program's wasm module, copied beside the bundle by the build.

import type { Program } from "../prosopon/program"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** `tiles::running_kept`, in and out as JSON. */
export function running_kept(asked: string): string

/** The handle on `dialectic_page::Desk`, as `prosopon/desktop.ts` calls it. */
export class DialecticDesk {
  constructor(kept: string | undefined, address: string)
  /** A `tileshost::Question` in, its answer out. */
  ask(question: string): string
  /** `dialectic_app::wanted` of the stores the desk wants. */
  wanted(base: string): string
}

export const DialecticPage: new (flags: string) => Program
export const DialecticStore: new (flags: string) => Program
export const DialecticBar: new (flags: string) => Program
