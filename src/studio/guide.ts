import type { Binding } from "../visualization/model";
import type { Event } from "../playback/types";
import type { History } from "../playback/history";
import { detail, labels } from "../playback/describe";
import { reason } from "../explore/explain";

const purpose: Record<string, string> = {
  edmonds:
    "残余容量のある辺を幅優先でたどり、最短の増加路の最小容量を流します。",
  push_relabel:
    "余剰のある頂点から高さが 1 低い隣へ流します。流せないときは高さを調整します。",
  yen: "最短路の各頂点を分岐点にします。元の次の辺と手前の頂点を除き、迂回候補の最小値を求めます。",
  splay:
    "探索した節点を親・祖父との位置関係に応じて回転させ、根まで引き上げます。",
  bplus:
    "親の境界キーで最初の葉を選び、右隣へのリンクを使って範囲の終端まで列挙します。",
  wavelet:
    "各ビットで安定に二分し、区間内の 0 の個数で指定順位の値が属する側を決めます。",
  persistent_uf:
    "指定した版から親配列を複製し、別の版を作ります。以前の版の集合関係は変わりません。",
  rabin:
    "窓のハッシュを先頭と末尾の文字で更新します。値が同じ候補だけを直接照合して衝突を除きます。",
  suffix_tree:
    "接尾辞を順に挿入します。辺の途中から文字が異なるときは共通部分を分けて新しい節点を作ります。",
  pal_tree:
    "両端を同じ文字で延長できる回文をたどり、新しい回文を登録して短い接尾回文へリンクします。",
  digit_sum:
    "上限と一致しているか、既に小さいかを区別し、各桁の和ごとに通り数を加えます。",
  bitset:
    "和をビット位置で表します。元の集合と重みの分だけ左へずらした集合の和集合を取ります。",
  reroot:
    "子の側にある節点は距離が 1 減り、残りは 1 増えます。親の距離の和から子の答えを求めます。",
  knuth:
    "隣り合う区間の最適な分割位置を上下限にして、連続する山を併合する最小費用を求めます。",
  delaunay: "3 点の外接円の内側にほかの点がないとき、その三角形を採用します。",
  voronoi:
    "格子点から各母点までの距離の二乗を比較して、最も近い点の色で領域を塗ります。",
  sweep:
    "左から順に水平線分を登録し、その位置にある垂直線分と交わるか調べてから終了する線分を外します。",
  johnson:
    "負の辺をポテンシャル h で補正し、各始点で最短距離を求めて元の重みに戻します。",
  bidir: "両端から同じ深さずつ広げ、両側から届いた頂点で距離の和を比較します。",
  hopcroft:
    "BFS で最短の増加路の層を決め、DFS でマッチングをまとめて増やします。",
  persistent:
    "更新位置を含む区間だけ複製します。以前の根からは更新前の合計を読めます。",
  sparse:
    "長さが 2 の累乗の区間を前計算し、左右の区間を重ねて最小値を求めます。",
  skiplist:
    "上の段で離れたキーまで移動し、目的の値を越えそうなら下の段へ降ります。",
  boyer:
    "末尾から照合し、一致しなかった文字がパターンに最後に出る位置を使ってずらします。",
  automaton:
    "文字を追加しながら遷移を結びます。必要なら状態を複製して接尾辞リンクを付け替えます。",
  edit_distance:
    "挿入・削除・置換の最小コストを表に入れ、右下から操作を逆向きに復元します。",
  matrix_power:
    "指数を半分にしながら行列を二乗します。奇数のときだけ累積した積に掛けます。",
  crt: "既存の合同式を保ちながら、周期の倍数を加えて次の条件を満たします。",
  gauss:
    "対角が 0 なら行を入れ替え、分数を作らずに下の行を消去し、下から解を求めます。",
  cuts: "子から親を経ずに戻れる最小の発見順を low に残し、橋と関節点を調べます。",
  euler: "未使用の辺を消しながら進み、行き止まりから順に経路を確定します。",
  zero_one:
    "コスト 0 は先頭、1 は末尾に置くことで、距離の小さい頂点から調べます。",
  btree: "満杯の子は先に分割し、中央値を親に移して挿入先を確保します。",
  treap: "キーの順序を保ちつつ、優先度が親より高い頂点を回転で上げます。",
  hld: "最大の部分木へ進む辺を重い辺とし、同じ道では先頭を引き継ぎます。",
  treedp:
    "親を採用したら子は見送ります。下から最適値を求め、根から採用を復元します。",
  interval: "短い区間から分割を試し、最小コストを与える切れ目を保存します。",
  digits: "上限と同じ接頭辞か、すでに小さいかを区別し、4 と 9 を除きます。",
  subset: "採用して合計を調べ、目標を超えたら選択を戻して除外を試します。",
  queens: "列と対角線の衝突を避け、置けなければ前の行からやり直します。",
  sudoku:
    "行・列・ブロックで未使用の数字を試し、候補が尽きたら前の空欄へ戻ります。",
  fft: "偶数側と奇数側の結果を回転因子と組み合わせ、和と差で 2 成分を得ます。",
  power:
    "指数の下位ビットが 1 のときだけ積に含め、底を二乗して次の桁へ進みます。",
  gcd: "共通の約数を保ったまま、除数と余りの組に置き換えます。",
  sieve: "小さい素因数の倍数は処理済みなので、基準の二乗から倍数を消します。",
  radix: "下の桁から順に、同じ桁の値同士の順序を保って並べます。",
  counting: "値ごとの出現回数を数え、小さい値からその回数だけ書き戻します。",
  shell: "離れた要素を先に整列し、間隔を縮めて最後は隣接要素を比較します。",
  bfs: "先に発見した頂点から取り出し、辺の本数が少ない順に調べます。",
  dfs: "最後に積んだ頂点から先へ進み、行き止まりで戻ります。",
  bubble: "逆順の隣接要素を交換し、走査の端に値を確定します。",
  dp: "小さな部分問題の結果を再利用して次のセルを決めます。",
  dijkstra: "未確定で最小の距離から、より短い経路を探します。",
  astar: "始点からの距離と残りの推定値を足して探索順を決めます。",
};
export function guide(h: History, e: Event | undefined, spec?: Binding) {
  if (!e) return "再生すると、現在の操作とその目的が表示されます。";
  const f = spec?.fields;
  const actual =
    e.kind === "ArrayWrite" || e.kind === "VariableChanged"
      ? e.name
      : undefined;
  const role = actual && Object.keys(f ?? {}).find((k) => f?.[k] === actual);
  const local: Record<string, string> = {
    "queens.pos":
      e.kind === "ArrayWrite" && e.value === -1
        ? "直前の配置を外し、この行の次の候補を探します。"
        : "衝突がなかった列に置き、次の行を試します。",
    "sudoku.board":
      e.kind === "ArrayWrite" && e.value === 0
        ? "候補を使い切ったので空欄に戻し、ひとつ前の選択をやり直します。"
        : "行・列・ブロックの制約を満たした数字を仮置きします。",
    "cuts.bridges":
      "子から親より前の頂点に戻れないので、この辺を取り除くと分断されます。",
    "cuts.cut":
      "この頂点を取り除くと、残った部分が互いに到達できなくなります。",
    "btree.root": "根が満杯なので、新しい根を作り木を 1 段高くします。",
    "interval.split":
      "これまでで最も少ない乗算回数を与えた分割位置を記録します。",
    "treedp.chosen": "親が選ばれていないため、この頂点を採用できます。",
    "zero_one.dist":
      "これまでの距離より短いか、初めて到達したため距離を記録します。",
    "digits.path": "保存した最大の候補から下位の桁を 1 つずつ取り出します。",
    "radix.output": "後ろから配置して、同じ桁を持つ要素の元の順序を保ちます。",
  };
  const hint =
    local[f?.atlas + "." + role] ??
    purpose[f?.algorithm ?? f?.method ?? ""] ??
    "";
  const now = detail(e) || labels[e.kind];
  let why = hint;
  if (e.kind === "Comparison")
    return (
      e.lhs +
      " " +
      e.op +
      " " +
      e.rhs +
      " は" +
      (e.result ? "成立" : "不成立") +
      "。" +
      (hint || "この真偽値を使って次の処理を決めます。")
    );
  if (e.kind === "FunctionEntered")
    why = "呼び出し元の変数を退避して、引数を新しいスコープに渡します。";
  if (e.kind === "FunctionReturned")
    why = h.tree.hits.some((n) => n.exit === e)
      ? "保存済みの値を返し、この先の再帰を省きました。"
      : "呼び出し元に戻り、結果を渡します。";
  if (e.kind === "ArrayWrite" || e.kind === "ArraySwap") {
    const msg = !f?.atlas && reason(h, e, spec);
    if (msg) return msg;
  }
  if (e.kind === "ExecutionFinished")
    return "実行完了。コンソールで結果を確認できます。";
  const fallback: Partial<Record<Event["kind"], string>> = {
    ArrayRead: "この要素を式の評価に使います。",
    ArrayWrite: "計算した値を記録し、以降の読み取りに使います。",
    ArrayCreated: "処理に使う領域と初期値を用意します。",
    ConditionEvaluated:
      e.kind === "ConditionEvaluated" && e.result
        ? "条件を満たすため本体へ進みます。"
        : "条件を満たさないため本体を飛ばします。",
    ArraySwap: "要素の並び順を変えます。",
    LoopIteration: "次の対象に同じ手順を適用します。",
    ScopeExited: "ブロック内の一時変数を破棄します。",
    VariableChanged: "次の処理で使う値を更新します。",
    Output: "計算した結果をコンソールに示します。",
  };
  return (
    now.slice(0, 62) +
    "　" +
    (why || fallback[e.kind] || e.flow?.expression || "")
  );
}
