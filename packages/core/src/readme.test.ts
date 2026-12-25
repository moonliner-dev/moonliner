import { expect, test } from "bun:test";
import * as core from "./index.ts";

const [readme, projectReadme] = await Promise.all(
  ["../README.md", "../../../README.md"].map((path) =>
    Bun.file(new URL(path, import.meta.url)).text(),
  ),
);

/** Runs a piece of a song with everything from this package, and a layout that is called `form`. */
function run(code: string): unknown {
  // In a block of its own, an example can have another layout.
  const body = `{ ${code.replace(/^import [^;]*;/, "").replace("export default", "return")} }`;
  const names = { form: core.layout({ intro: 4, build: 4, pause: 1, drop: 8 }), ...core };
  return new Function(...Object.keys(names), body)(...Object.values(names));
}

test("the examples in the READMEs run", () => {
  const examples = [...`${readme}${projectReadme}`.matchAll(/^```ts\n(.*?)^```/gms)].map(
    ([, code = ""]) => code,
  );
  expect(examples.length).toBeGreaterThan(3);
  for (const example of examples) run(example);
});

test("everything that the tables in the README show works", () => {
  const rows = readme?.match(/^\| .*$/gm) ?? [];
  const shown = rows.flatMap((row) => row.match(/`[^`]+\)`/g) ?? []);
  expect(shown.length).toBeGreaterThan(10);
  const given = 'const [line, a, b, harmony, roll] = Array(5).fill(melody("[C4 E4]:4 D4"));';
  for (const code of shown) {
    run(`${given} return ${code.slice(1, -1).replaceAll("\\|", "|")};`);
  }
});

test("the README names every function", () => {
  for (const name of Object.keys(core)) expect(readme).toMatch(new RegExp(`\\b${name}(\`|\\()`));
});
