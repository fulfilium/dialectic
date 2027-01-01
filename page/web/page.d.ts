// The program's wasm module, copied beside the bundle by the build.

import type { Program } from "../prosopon/program"
import type { Desk } from "./desktop"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

/** `tiles::running_kept`, in and out as JSON. */
export function running_kept(asked: string): string

/** `dialectic_page::Desk`, as `dialectic_app::door!` exports it. `address` is the one the document opens at. */
export class DialecticDesk {
  constructor(address: string)
  free(): void
}
export interface DialecticDesk extends Desk {}

export const DialecticPage: new (flags: string) => Program
export const DialecticStore: new (flags: string) => Program
export const DialecticBar: new (flags: string) => Program
