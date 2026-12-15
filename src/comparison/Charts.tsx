import { useMemo } from "react";
import { useSession } from "../store";
import {
  atStep,
  labels,
  measurements,
  metricHelp,
  type Metric,
} from "./metrics";
import "./comparison.css";

export function Spark({
  series,
  max,
  limit,
  position,
}: {
  series: number[];
  max: number;
  limit: number;
  position?: number;
}) {
  const height = 50,
    dx = 300 / Math.max(1, limit),
    dy = (height - 6) / Math.max(1, max);
  const last = series.length - 1;
  const pts = series
    .flatMap((n, i) =>
      i === 0 || i === last || i % Math.ceil(series.length / 500) === 0
        ? [i * dx + "," + (height - 3 - n * dy)]
        : [],
    )
    .join(" ");
  return (
    <svg
      className="spark"
      viewBox="0 0 300 50"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      {[3, 25, 47].map((y) => (
        <line
          key={y}
          x1="0"
          x2="300"
          y1={y}
          y2={y}
          stroke="#314054"
          strokeDasharray="3 4"
        />
      ))}
      <polyline
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        vectorEffect="non-scaling-stroke"
        points={pts}
      />
      {position !== undefined && (
        <line
          x1={position * dx}
          x2={position * dx}
          y1="0"
          y2="50"
          stroke="#f8c961"
        />
      )}
    </svg>
  );
}
export function Metrics() {
  const { history, step, seek } = useSession();
  const series = useMemo(() => measurements(history.events), [history]);
  const end = series.length - 1,
    index = atStep(series, step);
  if (end === 0)
    return <div className="empty">コードを実行すると集計を表示します</div>;
  return (
    <div className="metrics" title={metricHelp}>
      {(["comparisons", "swaps", "writes", "calls", "depth"] as Metric[]).map(
        (metric) => {
          const values = series.map((p) => p[metric]);
          const max = Math.max(...values);
          return (
            <button
              key={metric}
              title={labels[metric] + " の推移　グラフをクリックして移動"}
              onClick={(e) => {
                const box = e.currentTarget.getBoundingClientRect();
                const i = Math.max(
                  0,
                  Math.min(
                    end,
                    Math.round(((e.clientX - box.left) * end) / box.width),
                  ),
                );
                seek(series[i].step);
              }}
            >
              <span>
                {labels[metric]} <b>{values[index]}</b> /{" "}
                {metric === "depth" ? "最大 " : ""}
                {max}
              </span>
              <Spark series={values} max={max} limit={end} position={index} />
            </button>
          );
        },
      )}
    </div>
  );
}
