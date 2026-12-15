import { create } from "zustand";
import { execute, cancel } from "./engine";
import { samples } from "./samples";
import { History } from "./playback/history";
import type { Diagnostic } from "./playback/types";

type Session = {
  sample: number;
  source: string;
  drafts: string[];
  history: History;
  step: number;
  playing: boolean;
  busy: boolean;
  error?: Diagnostic;
  speed: number;
  animate: boolean;
  font: number;
  edit: (source: string) => void;
  load: (index: number) => void;
  run: (preview?: boolean) => Promise<void>;
  stop: () => void;
  toggle: () => void;
  seek: (step: number) => void;
  tick: () => void;
};
const empty = new History([]);
let generation = 0;
const clean = {
  history: empty,
  step: 0,
  playing: false,
  busy: false,
  error: undefined,
};
export const useSession = create<Session>((set, get) => ({
  ...clean,
  sample: 0,
  source: samples[0].source,
  drafts: samples.map((s) => s.source),
  speed: 1,
  animate: localStorage.motion !== "off",
  font: Number(localStorage.font) || 15,
  edit(source) {
    if (source === get().source) return;
    if (get().busy) cancel();
    generation++;
    const drafts = get().drafts.slice();
    drafts[get().sample] = source;
    set({ ...clean, source, drafts });
  },
  load(sample) {
    if (get().busy) cancel();
    generation++;
    set({ ...clean, sample, source: get().drafts[sample] });
    void get().run(true);
  },
  async run(preview = false) {
    const id = ++generation;
    set({ ...clean, busy: true });
    try {
      const result = await execute(get().source);
      if (id !== generation) return;
      if ("Err" in result) {
        set({ busy: false, error: result.Err });
        return;
      }
      const history = new History(result.Ok);
      const comparison = result.Ok.find(
        (e) => e.kind === "Comparison" && e.left && e.right,
      );
      const init = result.Ok.find((e) => e.kind === "ArrayCreated");
      set({
        busy: false,
        history,
        step: preview ? ((comparison ?? init)?.step ?? 0) : 0,
        playing: !preview,
      });
    } catch (error) {
      if (id === generation)
        set({
          busy: false,
          error: { line: 1, column: 1, message: String(error) },
        });
    }
  },
  stop() {
    generation++;
    if (get().busy) cancel();
    set({ busy: false, playing: false, step: 0 });
  },
  toggle() {
    const { playing, history, step, busy } = get();
    if (busy) return;
    if (!history.events.length) {
      void get().run();
      return;
    }
    set({ playing: !playing, step: step === history.events.length ? 0 : step });
  },
  seek(step) {
    set({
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
    const next =
      speed === 0
        ? history.events.length
        : Math.min(history.events.length, step + 1);
    set({ step: next, playing: next < history.events.length });
  },
}));
