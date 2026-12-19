import { it, expect } from "vitest";
import { appendTab, initialWorkspace } from "../src/editor/workspace";
import { checkpoints, restoreCopy } from "../src/editor/versions";
it("keeps old text and opens closed drafts as independent copies", () => {
  const w = initialWorkspace();
  Object.assign(
    w,
    appendTab(
      w,
      { id: "first", name: "test.rs", handle: {} },
      "old",
      "abc",
      [1],
    ),
  );
  const i = (w.sample = w.tabs[0].slot);
  const after = structuredClone(w);
  after.drafts[i] = "new";
  after.rules[i] = "x > 1";
  after.disabledRules[i] = true;
  expect(checkpoints(w, after, 100)[0].source).toBe("old");
  const [v] = checkpoints(after, { ...after, tabs: [], sample: 0 }, 200);
  expect(v.closed).toBe(true);
  const copy = restoreCopy(w, v, "second");
  expect(copy.tabs.at(-1).handle).toBeUndefined();
  expect(copy.drafts.slice(-2)).toEqual(["old", "new"]);
  expect(copy.inputs.at(-1)).toBe("abc");
  expect(copy.rules.at(-1)).toBe("x > 1");
  expect(copy.disabledRules.at(-1)).toBe(true);
  expect(copy.breaks.at(-1)).toEqual([1]);
});
