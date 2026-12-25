/**
 * Packs what npm gets of every package: `bun run pack out` writes the archives into `out`. Build the
 * packages first.
 */

import { join, resolve } from "node:path";
import { $, Glob } from "bun";

const root = join(import.meta.dir, "..");
const [out = ""] = process.argv.slice(2);
if (!out) throw new Error("give the folder to write to");

const licences = [...new Glob("LICENSE-*").scanSync(root)];
for (const path of new Glob("packages/*/package.json").scanSync(root)) {
  const folder = join(root, path, "..");
  // npm only takes a licence that is next to the package, and they are at the top of the repository.
  const copies = licences.map((name) => Bun.file(join(folder, name)));
  for (const [i, name] of licences.entries()) await copies[i]?.write(Bun.file(join(root, name)));
  // This writes the version of our own packages where `workspace:*` is.
  await $`bun pm pack --destination ${resolve(out)} --quiet`.cwd(folder);
  for (const copy of copies) await copy.delete();
}
