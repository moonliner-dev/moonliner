/** A mistake of whoever uses a command. It is told in words, without a stack. */
export class Mistake extends Error {}

/** A mistake in how a command was called. */
export class WrongUsage extends Mistake {}

/** Does something with a file. What goes wrong with it is a mistake in the file. */
export async function attempt<T>(file: string, call: () => T | Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    // The engine only stops like this if there is a mistake in Moonliner.
    const isOurs = error instanceof WebAssembly.RuntimeError || /^panicked at/.test(error.message);
    if (isOurs) throw error;
    const isMissing = "code" in error && error.code === "ENOENT";
    throw new Mistake(`${file}: ${isMissing ? "it doesn't exist" : error.message}`);
  }
}
