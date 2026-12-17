import type { Event } from "../playback/types";
import { distanceSum, knownDistance, type Overlay } from "./model";

export function CostStrip({ info, event }: { info: Overlay; event?: Event }) {
  const write =
    event?.kind === "ArrayWrite" && event.name === info.distanceName;
  const index = write ? event.index : (info.current ?? info.goal);
  if (index === undefined) return null;
  const g = info.distance[index],
    h = info.estimate[index];
  const label = write
    ? "距離を更新"
    : info.current !== undefined
      ? "探索中"
      : "ゴール";
  const show = knownDistance(info, index) || (write && info.reached.length > 0);
  return (
    <div className="cost-strip">
      <span className={write ? "updated" : ""}>
        {label} [{index}]
      </span>
      <span title="開始地点から現在までに得られた距離">
        距離 g <b>{show ? g : "∞"}</b>
      </span>
      {h !== undefined && (
        <>
          <span title="ゴールまでの推定距離">
            推定 h <b>{h}</b>
          </span>
          <span title="候補を選ぶ評価値 g + h">
            評価 f <b>{show ? distanceSum(g, h) : "∞"}</b>
          </span>
        </>
      )}
    </div>
  );
}
