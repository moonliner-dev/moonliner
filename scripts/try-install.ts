/**
 * Installs what `bun run pack` makes into empty projects, with npm, pnpm and Bun, and follows the
 * first steps of the README there. Build the packages first.
 */

import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { $ } from "bun";

const root = join(import.meta.dir, "..");
const readme = await Bun.file(join(root, "README.md")).text();
const [, song = ""] = readme.match(/^```ts\n(.*?)^```/ms) ?? [];
const [, steps = ""] = readme.match(/^```bash\n(npm install.*?)^```/ms) ?? [];

/** What to write in place of the start of each step. */
const managers: Record<string, Record<string, string>> = {
  npm: {},
  // It gives a song only what was installed by name.
  pnpm: { "npm install": "npx --yes pnpm@10.28.0 add", npx: "npx --yes pnpm@10.28.0 exec" },
  bun: { "npm install": "bun add", npm: "bun pm", npx: "bunx" },
};

const folder = await mkdtemp(join(tmpdir(), "moonliner-"));
await $`bun ${join(root, "scripts/pack.ts")} ${folder}`.quiet();
const { version } = await Bun.file(join(root, "packages/cli/package.json")).json();
const archive = (name: string) => `file:${join(folder, `${name}-${version}.tgz`)}`;
// These would come from npm.
const overrides = {
  "@moonliner/core": archive("moonliner-core"),
  "@moonliner/engine": archive("moonliner-engine"),
};

const packed = archive("moonliner");

const songs = new Set<string>();
for (const [name, words] of Object.entries(managers)) {
  const project = join(folder, name);
  await Bun.write(
    join(project, "package.json"),
    JSON.stringify({ overrides, pnpm: { overrides } }),
  );
  await Bun.write(join(project, "song.ts"), song);
  for (const step of steps.trim().split("\n")) {
    const command = step
      .replace(/^(npm install|npm|npx)/, (start) => words[start] ?? start)
      .split(" ")
      .map((word) => (word === "moonliner" && / install /.test(step) ? packed : word));
    console.log(`$ ${command.join(" ")}`);
    await $`${command}`.cwd(project);
  }
  const wav = await Bun.file(join(project, "song.wav")).bytes();
  songs.add(new Bun.CryptoHasher("sha256").update(wav).digest("hex"));
}
if (songs.size !== 1) throw new Error("the song isn't the same everywhere");

// An editor has to find the types as well.
const tsc = join(root, "node_modules/.bin/tsc");
await $`${tsc} --noEmit --strict --module nodenext --target es2024 --types "" song.ts`.cwd(
  join(folder, "pnpm"),
);
await rm(folder, { recursive: true });
