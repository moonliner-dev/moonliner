import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync } from "node:fs";
import { cp, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url));

/** What `bun run build` makes, for which Rust needs another target. */
const isBuilt = existsSync(here("../../engine/src/generated/engine_bg.wasm"));

/** A folder with a song and all its files, inside of this package so that songs find ours. */
let folder: string;
beforeAll(async () => {
  folder = await mkdtemp(here("../.test-"));
  await cp(here("../../../crates/player/tests/fixtures"), folder, { recursive: true });
});
afterAll(() => rm(folder, { recursive: true }));

/** Runs the command in that folder, as people do. */
async function moonliner(...args: string[]) {
  const command = Bun.spawn(["node", here("./main.ts"), ...args], {
    cwd: folder,
    stdout: "pipe",
    stderr: "pipe",
  });
  const [output, errors] = await Promise.all([command.stdout.text(), command.stderr.text()]);
  return { code: await command.exited, output, errors };
}

/** Writes a song that has one bar, a track and maybe more. */
function write(name: string, track: string, more = "") {
  return Bun.write(
    join(folder, name),
    `import { layout, melody, multisample, song, synth, track } from "@moonliner/core";

export default song({
  title: "Test",
  tempo: 120,
  layout: layout({ a: 1 }),
  tracks: [
    ${track},
  ],
  ${more}
});
`,
  );
}

test("help says what every command and option is for", async () => {
  const { code, output } = await moonliner();
  expect(code).toBe(0);
  const names = [...output.matchAll(/^ {2}(\w+) /gm)].map(([, name = ""]) => name);
  expect(names).toContain("check");
  for (const name of names) {
    const { code, output } = await moonliner(name, "--help");
    expect(code).toBe(0);
    expect(output).toContain(`Usage: moonliner ${name}`);
  }
});

test("a wrong call says what to write, and has a code of its own", async () => {
  const wrong = [["sing"], ["check"], ["check", "a.ts", "b.ts"], ["check", "a.ts", "--loud"]];
  for (const args of wrong) {
    const { code, output, errors } = await moonliner(...args);
    expect(code).toBe(2);
    expect(output).toBe("");
    expect(errors).toStartWith("error: ");
  }
});

describe.skipIf(!isBuilt)("check", () => {
  test("a song without mistakes", async () => {
    await write("good.ts", 'track("lead", synth(), melody("C4:1"))');
    expect(await moonliner("check", "good.ts")).toEqual({
      code: 0,
      output: "good.ts: no mistakes. 1 bar, 2.0 s\n",
      errors: "",
    });
  });

  test("a mistake in a melody has its line", async () => {
    await write("melody.ts", 'track("lead", synth(), melody("C4:2 H4"))');
    const { code, errors } = await moonliner("check", "melody.ts");
    expect(code).toBe(1);
    expect(errors).toMatch(/^error: melody\.ts:8:28: melody: .*`H4`.*\n$/);
  });

  test("a mistake in the code has its line", async () => {
    await write("code.ts", 'track("lead", synth(), melody("C4:1")');
    const { code, errors } = await moonliner("check", "code.ts");
    expect(code).toBe(1);
    expect(errors).toMatch(/^error: code\.ts:\d+/);
  });

  test("mistakes in the score have the names of their tracks", async () => {
    await write(
      "score.ts",
      'track("lead", synth({ filter1CutoffHz: 5 }), melody("C4:1"), { output: "x" })',
    );
    const { code, errors } = await moonliner("check", "score.ts");
    expect(code).toBe(1);
    expect(errors).toStartWith("error: score.ts: the score has 1 problem(s):\n- tracks[0] (lead)");
  });

  test("all files that are missing are listed", async () => {
    await write(
      "files.ts",
      'track("piano", multisample("owner/piano"), melody("C4:1"))',
      'recordings: { rain: "rain.wav" },',
    );
    const { code, errors } = await moonliner("check", "files.ts");
    expect(code).toBe(1);
    expect(errors).toContain("recordings[0] (rain): rain.wav: it doesn't exist");
    expect(errors).toContain("tracks[0] (piano).instrument: packs/owner/piano/instrument.json: ");
  });

  test("a file that exports nothing", async () => {
    await Bun.write(join(folder, "empty.ts"), "export const song = 1;\n");
    expect((await moonliner("check", "empty.ts")).errors).toContain("export default song(");
    expect((await moonliner("check", "nowhere.ts")).code).toBe(1);
  });
});
