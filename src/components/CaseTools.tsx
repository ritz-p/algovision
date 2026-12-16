import { useState } from "react";
import { estimate, fitsFor } from "../comparison/estimate";
import {
  formats,
  graphFormat,
  generated,
  type Format,
  type Measurement,
} from "../editor/experiments";
import type { TestCase } from "../editor/inputLab";
export function CaseTools({
  remaining,
  trials,
  running,
  add,
  measure,
  points,
}: {
  remaining: number;
  trials?: (
    kind: Format,
    n: number,
    seed: number,
    base: number,
    count: number,
  ) => void;
  running: boolean;
  add: (items: TestCase[]) => void;
  measure: (kind: Format, n: number, seed: number, base: number) => void;
  points: Measurement[];
}) {
  const [kind, setKind] = useState<Format>("array"),
    [n, size] = useState(16),
    [seed, random] = useState(1),
    [base, from] = useState(1),
    [count, many] = useState(3),
    [rounds, repeat] = useState(30);
  const graph = graphFormat(kind);
  const minimum = kind === "cycle" ? 3 : graph ? 2 : 1;
  const valid =
    Number.isInteger(n) &&
    n >= minimum &&
    n <= (graph ? 64 : 256) &&
    Number.isSafeInteger(seed) &&
    seed >= 0 &&
    seed <= 2147483647;
  const peak = Math.max(1, ...points.map((p) => p.operations));
  const ok = points.filter((p) => !p.error);
  return (
    <div className="case-tools">
      <fieldset disabled={running}>
        <label>
          入力形式
          <select
            value={kind}
            onChange={(e) => setKind(e.target.value as Format)}
          >
            {Object.entries(formats).map(([k, v]) => (
              <option key={k} value={k}>
                {v}
              </option>
            ))}
          </select>
        </label>
        <label>
          サイズ N
          <input
            type="number"
            value={n}
            min={minimum}
            max={graph ? 64 : 256}
            onChange={(e) => size(e.target.valueAsNumber || 0)}
          />
        </label>
        <label>
          シード
          <input
            type="number"
            min={0}
            value={seed}
            onChange={(e) => random(e.target.valueAsNumber || 0)}
          />
        </label>
        {(graph || kind === "permutation") && (
          <label>
            {graph ? "頂点番号" : "先頭値"}
            <select value={base} onChange={(e) => from(+e.target.value)}>
              <option value="1">1 始まり</option>
              <option value="0">0 始まり</option>
            </select>
          </label>
        )}
        <label>
          追加件数
          <input
            type="number"
            min={1}
            max={remaining}
            value={count}
            onChange={(e) => many(+e.target.value)}
          />
        </label>
        <button
          disabled={
            !valid || count > remaining || count < 1 || !Number.isInteger(count)
          }
          onClick={() => add(generated(kind, n, seed, base, count))}
        >
          生成して追加
        </button>
        <button
          disabled={!valid || n <= minimum}
          onClick={() => measure(kind, n, seed, base)}
        >
          操作数を計測
        </button>
        <label>
          試行回数
          <input
            type="number"
            min="1"
            max="1000"
            value={rounds}
            onChange={(e) => repeat(+e.target.value)}
          />
        </label>
        <button
          disabled={
            !trials ||
            remaining < 2 ||
            !valid ||
            !Number.isInteger(rounds) ||
            rounds < 1 ||
            rounds > 1000
          }
          onClick={() => trials?.(kind, n, seed, base, rounds)}
        >
          ランダムテスト
        </button>
      </fieldset>
      <small>
        「愚直解と比較」に参照解を入力すると、シードを順に変えて比較し、最初の
        WA を自動縮小します。空きが 2 件必要です。
      </small>
      <small>
        {graph
          ? "N M と連結な単純グラフ（" + minimum + "〜64 頂点）"
          : kind === "permutation"
            ? "先頭値から N 個の連続整数を並べ替え"
            : kind === "unique"
              ? "0〜9999 から重複なしで N 個"
              : "N と整数列（1〜256 要素）"}{" "}
        ・ 追加可能 {remaining} 件。計測は指定 N まで段階的に実行します。
      </small>
      {points.length > 0 && (
        <div className="bench" aria-label="操作回数の実測">
          <strong>直近の計測　N ／ 操作数 ／ 履歴数</strong>
          <p>
            計算量の目安　
            {estimate(
              ok.map((p) => p.size),
              ok.map((p) => p.operations),
            )}
            　（成功 {ok.length} / {points.length} 点）
          </p>
          <small>
            成功した異なる N が 5 点以上、最大 N が 6
            以上で推定。失敗した点を除くため、入力の偏りにご注意ください。
          </small>
          {fitsFor(
            ok.map((p) => p.size),
            ok.map((p) => p.operations),
          )
            .slice(0, 3)
            .map((f) => (
              <div key={f.label}>
                <span>O({f.label})</span>
                <div>
                  <i style={{ width: 100 * f.score + "%" }} />
                </div>
                <b>R² {f.score.toFixed(4)}</b>
              </div>
            ))}
          <small>
            操作数への当てはまりが良い順に最大3候補。入力分布で変わるため、同じ条件でシードも変えて確認してください。
          </small>
          {points.map((p) => (
            <div key={p.size}>
              <span>{p.size}</span>
              {p.error ? (
                <span className="case-error">{p.error}</span>
              ) : (
                <>
                  <div>
                    <i style={{ width: (100 * p.operations) / peak + "%" }} />
                  </div>
                  <b>{p.operations}</b>
                  <span>{p.steps}</span>
                </>
              )}
            </div>
          ))}
          <small>
            比較・配列の読み書き／削除／交換・変数更新・ループ反復の合計
          </small>
        </div>
      )}
    </div>
  );
}
