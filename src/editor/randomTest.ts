import { generated, validGenerated, type Format } from "./experiments";
import {
  runCases,
  type Result,
  type CompareOptions,
  type TestCase,
} from "./inputLab";
import { shrink } from "./shrink";

export type Trial = { item: TestCase; answer: Result };
export async function randomTest(
  source: string,
  options: CompareOptions,
  format: Format,
  n: number,
  seed: number,
  base: number,
  count: number,
  alive: () => boolean,
  progress: (message: string) => void,
  run?: Parameters<typeof runCases>[4],
) {
  if (!options.reference?.trim()) throw Error("参照解を入力してください");
  if (!Number.isInteger(count) || count < 1 || count > 1000)
    throw Error("試行回数は1〜1,000回です");
  for (let i = 0; i < count && alive(); i++) {
    const current = seed + i;
    const [item] = generated(format, n, current, base, 1);
    progress("比較中　" + (i + 1) + " / " + count + "　シード " + current);
    let answer: Result | undefined;
    await runCases(
      source,
      [item],
      alive,
      (_, r) => {
        answer = r;
      },
      run,
      options,
    );
    if (!alive() || !answer) return;
    if (answer.status === "AC") continue;
    const trials: Trial[] = [{ item, answer }];
    if (answer.status === "WA") {
      const reduced = await shrink(
        source,
        item,
        options,
        alive,
        (k) => progress("WA　シード " + current + "　縮小中 " + k + " / 64"),
        run,
        (input) => validGenerated(format, input, base),
      );
      if (!alive()) return;
      if (reduced) trials.push(reduced);
    }
    return {
      trials,
      message:
        answer.status +
        "　" +
        (i + 1) +
        " 回目・シード " +
        current +
        (answer.status === "WA"
          ? trials.length === 2
            ? "　元の入力と縮小結果を追加"
            : "　元の入力を追加（縮小なし）"
          : "　実行エラーの入力を追加"),
    };
  }
  if (alive())
    return {
      trials: [],
      message:
        count + " 回すべて一致　シード " + seed + "〜" + (seed + count - 1),
    };
}
