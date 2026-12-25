import { readFile } from "node:fs/promises";

/** The engine, because Node can't fetch files. */
export function file() {
  return readFile(new URL("./generated/engine_bg.wasm", import.meta.url));
}
