// The program's wasm module, copied beside the bundle by the build.

import type run from "../prosopon/run"

export default function init(input: { readonly module_or_path: URL | string }): Promise<unknown>

export const DialecticPage: new (flags: string) => run.Module
