import { useMemo } from "react";
import { useSession } from "../store";
import { profile } from "./metrics";
export function Complexity() {
  const { history, seek } = useSession();
  const { peak, loops } = useMemo(() => profile(history.events), [history]);
  if (!peak.step) return <div className="empty">実行後に表示します</div>;
  return (
    <div className="complexity">
      <div>
        全実行　<strong>{peak.step}</strong> ステップ　反復{" "}
        <strong>{peak.iterations}</strong> 回
        <small>「コード比較」→「サイズ別に計測」で時間と空間の増加を推定</small>
      </div>
      <div title="生存する変数、配列要素、呼び出し枠を各 1 として数えたピーク。入力を含みます。">
        最大空間 <strong>{peak.space}</strong> 単位
        <small>
          呼び出し深さ {peak.peak}　最大{" "}
          {Math.max(0, ...loops.map((l) => l.depth))} 重ループ
        </small>
      </div>
      {loops.map((loop) => (
        <button
          key={loop.step}
          title="最初の実行へ移動"
          onClick={() => seek(loop.step)}
        >
          L{loop.line}　{loop.count} 回<small>{loop.depth} 階層目</small>
        </button>
      ))}
    </div>
  );
}
