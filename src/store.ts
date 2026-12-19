import {
  changes,
  remember,
  resume,
  type DataPoint,
  type Anchor,
} from "./playback/dataPoint";
import { matches, firstHit } from "./explore/condition";
import type { Selection } from "./explore/activity";
import { infer } from "./visualization/infer";
import { preview } from "./visualization/model";
import { jump, stops, breakpoint } from "./playback/focus";
import { create } from "zustand";
import { execute, cancel } from "./engine";
import { samples, scratch } from "./samples";
import { History } from "./playback/history";
import type { Diagnostic } from "./playback/types";

import { initialWorkspace, type Workspace } from "./editor/workspace";
type Session = Workspace & {
  storageError?: string;
  route?: { points: number[]; partial: boolean };
  restore: (data: {
    source: string;
    stdin?: string;
    step: number;
    focus: boolean;
    events: History["events"];
  }) => void;
  studioOpen?: boolean;
  selection?: Selection;
  inspectHistory: (t: Selection) => void;
  enableRule: (on: boolean) => void;
  hits: number[];
  anchor?: Anchor;
  cell?: DataPoint;
  dataHits: number[];
  monitor: (cell?: DataPoint) => void;
  resumed?: number;
  setRule: (text: string) => void;
  toggleBreak: (line: number) => void;
  clearBreaks: () => void;
  stoppedAt?: number;
  views: ReturnType<typeof infer>;
  auto: boolean;
  comparing: boolean;
  setComparing: (value: boolean) => void;
  setAuto: (auto: boolean) => void;
  source: string;
  history: History;
  step: number;
  playing: boolean;
  reverse: boolean;
  undoStep?: number;
  rewind: () => void;
  busy: boolean;
  error?: Diagnostic;
  speed: number;
  focus: boolean;
  points: number[];
  move: (dir: number) => void;
  animate: boolean;
  font: number;
  edit: (source: string, stdin?: string) => void;
  load: (index: number, example?: { source: string; stdin: string }) => void;
  run: (preview?: boolean, target?: number) => Promise<void>;
  stop: () => void;
  pauseForInput: () => void;
  toggle: () => void;
  seek: (step: number) => void;
  tick: () => void;
};
const empty = new History([]);
let generation = 0;
const clean = {
  route: undefined,
  hits: [] as number[],
  dataHits: [] as number[],
  anchor: undefined,
  cell: undefined,
  resumed: undefined,
  selection: undefined,
  views: infer("", []),
  points: [] as number[],
  history: empty,
  step: 0,
  playing: false,
  reverse: false,
  undoStep: undefined,
  busy: false,
  error: undefined,
  stoppedAt: undefined,
};
export const useSession = create<Session>((set, get) => ({
  ...clean,
  ...initialWorkspace(),
  comparing: false,
  setComparing(value) {
    if (value && get().busy) return;
    const pending =
      get().auto &&
      !get().history.events.length &&
      !get().error &&
      get().source.trim();
    generation++;
    set({ comparing: value, playing: false });
    if (!value && pending) void get().run(true);
  },
  auto: localStorage.autoPreview !== "off",
  setAuto(auto) {
    localStorage.autoPreview = auto ? "on" : "off";
    set({ auto });
    if (auto && !get().history.events.length && !get().busy)
      void get().run(true);
  },
  inspectHistory(selection) {
    set({ selection, playing: false });
  },
  enableRule(on) {
    const { sample, disabledRules } = get();
    set({
      disabledRules: disabledRules.map((flag, i) =>
        i === sample ? !on : flag,
      ),
      stoppedAt: undefined,
      playing: false,
    });
  },
  monitor(cell) {
    set({
      cell,
      dataHits: changes(get().history, cell),
      playing: false,
      stoppedAt: undefined,
    });
  },
  setRule(text) {
    const { history, rules, sample } = get();
    const hits = matches(history, text);
    set({
      disabledRules: get().disabledRules.map((flag, i) =>
        i === sample ? false : flag,
      ),
      rules: rules.map((r, i) => (i === sample ? text : r)),
      hits,
      playing: false,
      stoppedAt: undefined,
    });
  },
  toggleBreak(line) {
    const { sample, breaks } = get();
    const list = breaks[sample];
    set({
      breaks: breaks.map((b, i) =>
        i !== sample
          ? b
          : list.includes(line)
            ? list.filter((l) => l !== line)
            : [...list, line],
      ),
      stoppedAt: undefined,
    });
  },
  clearBreaks() {
    set({
      breaks: get().breaks.map((b, i) => (i === get().sample ? [] : b)),
      stoppedAt: undefined,
    });
  },
  source: samples[0].source,
  speed: 1,
  focus: true,
  move(dir) {
    const s = get();
    s.seek(
      s.route
        ? jump(s.route.points, s.step, dir)
        : s.focus
          ? jump(s.points, s.step, dir)
          : s.step + dir,
    );
  },
  animate: localStorage.motion !== "off",
  font: Number(localStorage.font) || 15,
  edit(source, stdin = get().inputs[get().sample]) {
    if (source === get().source && stdin === get().inputs[get().sample]) return;
    const inputs = get().inputs.slice();
    inputs[get().sample] = stdin;
    if (get().busy) cancel();
    generation++;
    const drafts = get().drafts.slice();
    drafts[get().sample] = source;
    if (source.split("\n").length !== get().source.split("\n").length)
      get().clearBreaks();
    const { step, history, cell, anchor } = get();
    set({
      ...clean,
      source,
      drafts,
      inputs,
      cell,
      anchor: anchor ?? remember(get().source, history.events, step),
    });
    // Debounce edits, leaving manual execution, sample changes and stop in control.
    if (get().auto) {
      const id = generation;
      setTimeout(() => {
        if (
          id === generation &&
          get().auto &&
          source.trim() &&
          !get().comparing
        )
          void get().run(true);
      }, 750);
    }
  },
  restore({ source, stdin = "", step, focus, events }) {
    const history = new History(events),
      views = infer(source, events);
    const drafts = get().drafts.slice();
    drafts[scratch] = source;
    const inputs = get().inputs.slice();
    inputs[scratch] = stdin;
    generation++;
    set({
      ...clean,
      history,
      views,
      step,
      focus,
      source,
      drafts,
      inputs,
      sample: scratch,
      breaks: get().breaks.map((b, i) => (i === scratch ? [] : b)),
      rules: get().rules.map((r, i) => (i === scratch ? "" : r)),
      points: stops(
        events,
        views.primary,
        !views.primary?.fields.atlas &&
          history.tree.automatic &&
          views.primary?.origin !== "comment",
      ),
    });
  },
  load(sample, example) {
    if (get().busy) cancel();
    generation++;
    set({ ...clean, sample, source: get().drafts[sample] });
    if (example) get().edit(example.source, example.stdin);
    void get().run(true);
  },
  async run(previewOnly = false, target?: number) {
    const id = ++generation;
    const { anchor, cell } = get();
    set({ ...clean, busy: true, anchor, cell });
    try {
      const result = await execute(get().source, get().inputs[get().sample]);
      if (id !== generation) return;
      if ("Err" in result) {
        const { history: events = [], ...error } = result.Err;
        const history = new History(events);
        set({
          busy: false,
          error,
          history,
          hits: matches(history, get().rules[get().sample]),
          dataHits: changes(history, cell),
          step: events.length,
          views: infer(get().source, events),
          points: [
            ...new Set([
              ...stops(events),
              ...(events.length ? [events.length] : []),
            ]),
          ],
        });
        return;
      }
      const history = new History(result.Ok);
      const views = infer(get().source, result.Ok);
      const restored =
        target === undefined && anchor
          ? resume(anchor, get().source, result.Ok)
          : undefined;
      const spec = views.primary;
      const tree = history.tree;
      const useTree =
        !spec?.fields.atlas && tree.automatic && spec?.origin !== "comment";
      set({
        busy: false,
        history,
        views,
        hits: matches(history, get().rules[get().sample]),
        dataHits: changes(history, cell),
        points: stops(result.Ok, spec, useTree),
        anchor: undefined,
        resumed: restored,
        step:
          restored ??
          (target !== undefined
            ? Math.min(target, result.Ok.length)
            : previewOnly
              ? useTree
                ? tree.preview
                : preview(result.Ok, spec)
              : 0),
        playing: restored === undefined && target === undefined && !previewOnly,
      });
    } catch (error) {
      if (id === generation)
        set({
          busy: false,
          error: { line: 1, column: 1, message: String(error) },
        });
    }
  },
  pauseForInput() {
    generation++;
    set({ playing: false });
  },
  stop() {
    generation++;
    if (get().busy) cancel();
    set({
      anchor: undefined,
      resumed: undefined,
      busy: false,
      playing: false,
      step: 0,
      stoppedAt: undefined,
    });
  },
  rewind() {
    const s = get();
    if (s.busy || !s.history.events.length) return;
    const pause = s.reverse && s.playing;
    set({
      reverse: !pause,
      playing: !pause,
      undoStep: undefined,
      stoppedAt: undefined,
      step: s.step || s.route?.points.at(-1) || s.history.events.length,
    });
  },
  toggle() {
    const { playing, history, step, busy } = get();
    if (busy) return;
    if (!history.events.length) {
      void get().run();
      return;
    }
    set({
      stoppedAt: undefined,
      playing: !playing,
      reverse: false,
      undoStep: undefined,
      step:
        step >= (get().route?.points.at(-1) ?? history.events.length)
          ? 0
          : step,
    });
  },
  seek(step) {
    const { route } = get();
    set({
      route:
        route && step !== 0 && !route.points.includes(step) ? undefined : route,
      stoppedAt: undefined,
      step: Math.max(
        0,
        Math.min(get().history.events.length, Math.round(step)),
      ),
      playing: false,
    });
  },
  tick() {
    const { playing, history, step, speed } = get();
    if (!playing) return;
    const path = get().route?.points;
    if (get().reverse) {
      const { focus, points, disabledRules, hits, breaks, sample } = get();
      let next = !speed
        ? 0
        : path?.length
          ? jump(path, step, -1)
          : focus
            ? jump(points, step, -1)
            : Math.max(0, step - 1);
      let stoppedAt: number | undefined;
      if (!path?.length) {
        const data = get().dataHits.findLast((n) => n < step && n >= next);
        const hit = disabledRules[sample]
          ? undefined
          : hits.findLast((n) => n < step && n >= next);
        for (let i = step - 1; i >= Math.max(1, next); i--) {
          const e = history.events[i - 1];
          if (
            i === data ||
            i === hit ||
            (e.kind === "LineExecuted" && breaks[sample].includes(e.line))
          ) {
            next = i;
            stoppedAt = e.line;
            break;
          }
        }
      }
      const running = next > 0 && stoppedAt === undefined;
      set({
        step: next,
        playing: running,
        reverse: running,
        undoStep: running ? step : undefined,
        stoppedAt,
      });
      return;
    }
    if (path?.length) {
      const end = path.at(-1)!;
      const next = speed === 0 ? end : jump(path, step, 1);
      set({ step: next, playing: next < end, stoppedAt: undefined });
      return;
    }
    const next =
      speed === 0
        ? history.events.length
        : get().focus
          ? jump(get().points, step, 1)
          : Math.min(history.events.length, step + 1);
    const { breaks, sample } = get();
    const hit = breakpoint(history.events, step, next, breaks[sample]);
    const rule = get().disabledRules[sample]
      ? undefined
      : firstHit(get().hits, step, next);
    const data = firstHit(get().dataHits, step, next);
    const conditionHit = rule && data ? Math.min(rule, data) : (rule ?? data);
    if (conditionHit && (!hit || conditionHit <= hit.step)) {
      set({
        step: conditionHit,
        playing: false,
        stoppedAt: history.events[conditionHit - 1].line,
      });
      return;
    }
    if (hit) {
      set({ step: hit.step, playing: false, stoppedAt: hit.line });
      return;
    }
    set({
      step: next,
      playing: next < history.events.length,
      stoppedAt: undefined,
    });
  },
}));
