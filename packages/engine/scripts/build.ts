/**
 * Builds the engine for JavaScript from `crates/wasm`, and puts it where the package needs it. The
 * engine itself isn't kept in the repository, but the code that comes with it is, because types are
 * checked against it. With `--check`, reports whether that is up to date instead of changing it.
 */

import { existsSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $ } from "bun";

const target = "wasm32-unknown-unknown";
const generated = join(import.meta.dir, "../src/generated");
const engine = "engine_bg.wasm";
const code = ["engine.js", "engine.d.ts"];

const library = (await $`rustc --print target-libdir --target ${target}`.text()).trim();
if (existsSync(library) || process.env.CI) {
  await build();
} else {
  console.warn(
    `Skipped: the engine for JavaScript can't be built without \`rustup target add ${target}\`. ` +
      "The tests that need it are skipped too, unless it was built before. CI runs them all.",
  );
}

// TypeScript only writes what it has translated itself.
for (const name of [engine, ...code]) {
  const file = Bun.file(join(generated, name));
  if (await file.exists()) await Bun.write(join(import.meta.dir, "../dist/generated", name), file);
}

async function build() {
  await $`cargo build --locked --package moonliner-wasm --profile wasm --target ${target}`;
  const { target_directory } = await $`cargo metadata --format-version 1 --no-deps`.json();
  const built = join(target_directory, target, "wasm/moonliner_wasm.wasm");

  const folder = await mkdtemp(join(tmpdir(), "moonliner-"));
  // The names of functions are only for debuggers, and are a tenth of the file.
  await $`wasm-bindgen --target web --remove-name-section --out-name engine --out-dir ${folder} ${built}`;
  await Bun.write(join(generated, engine), Bun.file(join(folder, engine)));
  for (const name of code) {
    const text = Bun.file(join(folder, name));
    const kept = Bun.file(join(generated, name));
    if (!process.argv.includes("--check")) {
      await Bun.write(kept, text);
    } else if (!(await kept.exists()) || (await kept.text()) !== (await text.text())) {
      console.error(`${name} is out of date. Run \`bun run build\`.`);
      process.exitCode = 1;
    }
  }
  await rm(folder, { recursive: true });
}
