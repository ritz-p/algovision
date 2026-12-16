import { generate } from "./Generate";
import type { Pair } from "./runner";
export async function minimize(
  data: number[],
  fails: (v: number[]) => Promise<boolean>,
) {
  let best = data;
  // Restart after each deletion. A pass without improvement certifies 1-minimality.
  for (let i = 0; i < best.length && best.length > 1;) {
    const next = best.filter((_, j) => i !== j);
    if (await fails(next)) {
      best = next;
      i = 0;
    } else i++;
  }
  return best;
}
export async function counterexample(
  seed: number,
  run: (a: number[]) => Promise<Pair | undefined>,
  progress: (s: string) => void,
) {
  const mismatch = (pair: Pair) =>
    JSON.stringify(pair[0].resultValue) !== JSON.stringify(pair[1].resultValue);
  for (let i = 0; i < 20; i++) {
    const data = generate(
      i % 4 === 1 ? "repeat" : i === 2 ? "reverse" : "random",
      2 + (((i + 1) * 5) % 11),
      seed + i,
    );
    progress("自動テスト " + (i + 1) + " / 20");
    const first = await run(data);
    if (!first) return;
    if (!mismatch(first)) continue;
    let last = first;
    const tiny = await minimize(data, async (a) => {
      progress("反例を縮小中 ・ " + a.length + " 要素を試行");
      try {
        const p = await run(a);
        if (p && mismatch(p)) {
          last = p;
          return true;
        }
      } catch {
        /* A runtime error is not evidence of the same mismatch. */
      }
      return false;
    });
    return { tiny, last, data, trial: i + 1 };
  }
}
