/**
 * Prepares a release. Writes the next version into every package, and the changes since the last
 * release into the changelog.
 *
 * The version follows from the titles of the commits. To choose it yourself, give it as an
 * argument: `bun run release 1.0.0`.
 */

import { $, Glob } from "bun";

const tag = Bun.argv[2] ? `v${Bun.argv[2]}` : (await $`git-cliff --bumped-version`.text()).trim();
const version = tag.slice(1);

async function replaceVersion(path: string, line: RegExp) {
  const text = await Bun.file(path).text();
  if (!line.test(text)) throw new Error(`${path} has no version`);
  await Bun.write(
    path,
    text.replace(line, (_, before, after) => `${before}${version}${after}`),
  );
}

await replaceVersion("Cargo.toml", /^(version = ")[^"]+(")$/m);
for await (const path of new Glob("packages/*/package.json").scan()) {
  await replaceVersion(path, /^( {2}"version": ")[^"]+(",)$/m);
}
await $`cargo update --workspace --offline`.quiet();
await $`git-cliff --tag ${tag} --output CHANGELOG.md`.quiet();
console.log(version);
