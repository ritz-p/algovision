import { useState } from "react";
const patterns = {
  random: "乱数",
  reverse: "逆順（バブル・挿入の交換数最大）",
  sorted: "昇順",
  repeat: "重複多数",
  edge: "境界値",
  one: "1 要素",
};
type Pattern = keyof typeof patterns;
export function generate(pattern: Pattern, n: number, seed: number) {
  if (!Number.isInteger(n) || n < 1 || n > 24 || !Number.isSafeInteger(seed))
    throw Error("個数とシードを確認してください");
  let state = seed >>> 0;
  return Array.from({ length: pattern === "one" ? 1 : n }, (_, i) => {
    state = (Math.imul(1664525, state) + 1013904223) >>> 0;
    const u = state / 4294967296;
    switch (pattern) {
      case "sorted":
        return i + 1;
      case "reverse":
        return n - i;
      case "repeat":
        return Math.floor(u * 3) - 1;
      case "edge":
        return [-9999, 9999, 0, -1, 1][i % 5];
      case "one":
        return 0;
      default:
        return Math.floor(u * 199) - 99;
    }
  });
}
export function Generate({
  onInput,
  disabled,
}: {
  onInput: (s: string) => void;
  disabled: boolean;
}) {
  const [kind, set] = useState<Pattern>("random"),
    [n, size] = useState("12"),
    [seed, change] = useState("42");
  const random = kind === "random" || kind === "repeat";
  const count = kind === "one" ? 1 : Number(n),
    key = random ? Number(seed) : 0;
  return (
    <div
      className="generator"
      style={{
        display: "flex",
        alignItems: "center",
        flexWrap: "wrap",
        gap: 6,
        fontSize: 13,
      }}
    >
      <select
        aria-label="入力パターン"
        value={kind}
        onChange={(e) => set(e.target.value as Pattern)}
      >
        {Object.entries(patterns).map(([k, v]) => (
          <option key={k} value={k}>
            {v}
          </option>
        ))}
      </select>
      {kind !== "one" && (
        <label>
          個数{" "}
          <input
            style={{ width: 60 }}
            type="number"
            min={1}
            max={24}
            value={n}
            onChange={(e) => size(e.target.value)}
          />
        </label>
      )}
      {random && (
        <label>
          シード{" "}
          <input
            style={{ width: 82 }}
            type="number"
            value={seed}
            onChange={(e) => change(e.target.value)}
          />
        </label>
      )}
      <button
        disabled={
          disabled ||
          count < 1 ||
          count > 24 ||
          !Number.isInteger(count) ||
          !Number.isSafeInteger(key) ||
          (random && !seed)
        }
        onClick={() => onInput(generate(kind, count, key).join(", "))}
      >
        入力生成
      </button>
    </div>
  );
}
