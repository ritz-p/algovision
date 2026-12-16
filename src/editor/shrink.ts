import {
  byteLength,
  runCases,
  type Result,
  type CompareOptions,
  type TestCase,
} from "./inputLab";

// Preserve a recognized length header during chunk deletion. Avoid inventing
// an expected output for a modified input: every candidate needs a fresh oracle.
export function* candidates(input: string) {
  const rows = input.trim().split(/\r?\n/);
  const tokens = input.trim().split(/\s+/);
  const head = rows[0].trim().split(/\s+/);
  const graph =
    head.length === 2 &&
    head.every((x) => /^\d+$/.test(x)) &&
    +head[1] === rows.length - 1 &&
    rows.slice(1).every((x) => /^\s*\d+\s+\d+(\s+-?\d+)?\s*$/.test(x));
  const array =
    !graph && /^\d+$/.test(tokens[0]) && +tokens[0] === tokens.length - 1;
  const parts = graph
    ? rows.slice(1)
    : array
      ? tokens.slice(1)
      : rows.length === 1
        ? tokens
        : rows;
  const join = (a: string[]) =>
    graph
      ? head[0] + " " + a.length + "\n" + a.join("\n") + "\n"
      : array
        ? a.length + (head.length === 1 ? "\n" : " ") + a.join(" ") + "\n"
        : a.join(rows.length === 1 ? " " : "\n") + "\n";
  for (
    let size = Math.ceil(parts.length / 2);
    size >= 1;
    size = Math.floor(size / 2)
  ) {
    for (let i = 0; i < parts.length; i += size) {
      if (!graph && i === 0 && size === parts.length) continue;
      yield join(parts.slice(0, i).concat(parts.slice(i + size)));
    }
  }
  if (graph) return;
  for (const [i, x] of parts.entries()) {
    if (!/^-?\d+$/.test(x) || +x === 0) continue;
    for (const simple of ["0", +x < 0 ? "-1" : "1"]) {
      if (Math.abs(+simple) >= Math.abs(+x)) continue;
      const next = parts.slice();
      next[i] = simple;
      yield join(next);
    }
  }
}
export async function shrink(
  source: string,
  item: TestCase,
  options: CompareOptions,
  alive: () => boolean,
  progress: (n: number) => void,
  run?: Parameters<typeof runCases>[4],
  allowed: (input: string) => boolean = () => true,
) {
  if (!options.reference) throw Error("参照解が必要です");
  let best = item.stdin,
    answer: Result | undefined;
  const seen = new Set([best]);
  let attempts = 0,
    generated = 0;
  while (attempts < 64 && alive()) {
    let changed = false;
    for (const input of candidates(best)) {
      if (!alive() || attempts >= 64 || ++generated > 256) break;
      if (
        seen.has(input) ||
        byteLength(input) > byteLength(best) ||
        !allowed(input)
      )
        continue;
      seen.add(input);
      progress(++attempts);
      let candidate: Result | undefined;
      await runCases(
        source,
        [{ ...item, stdin: input }],
        alive,
        (_, result) => {
          candidate = result;
        },
        run,
        options,
      );
      if (candidate?.status === "WA" && candidate.reference !== undefined) {
        best = input;
        answer = candidate;
        changed = true;
        break;
      }
    }
    if (!changed) break;
  }
  if (!alive() || !answer) return;
  return {
    item: {
      ...item,
      name: ("縮小 · " + item.name).slice(0, 60),
      stdin: best,
      judge: false,
      expected: "",
    },
    answer,
  };
}
