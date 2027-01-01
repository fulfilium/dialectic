// The program's wasm module, copied beside the bundle by the build.

import type { Program } from "../prosopon/program"
import type { Desk } from "./desktop"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** `ScreenLeaf`: the application whose page it is. */
export type Leaf = { readonly type: "Notes" | "Dialectic"; readonly leaf: null }

export function running_kept(asked: string): string

export class NotesDesk {
  constructor(address: string)
  free(): void
}
export interface NotesDesk extends Desk {}

export const NotesPage: new (flags: string) => Program
export const ClaimsPage: new (flags: string) => Program
export const ClaimsStore: new (flags: string) => Program
export const BarPage: new (flags: string) => Program
