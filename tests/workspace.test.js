import { it, expect, vi } from "vitest";
import {
  appendTab,
  encodeSource,
  initialWorkspace,
  restoreWorkspace,
  snapshot,
  writeRust,
} from "../src/editor/workspace";
import { scratch } from "../src/samples";
import { unsupported, bindings } from "../src/editor/assistance";

it("教材と同名タブを区別し、入力・停止位置・条件と最後のタブを復元する", () => {
  const w = initialWorkspace();
  w.drafts[0] = "changed";
  w.inputs[0] = "12";
  for (const id of ["a", "b", "c"])
    Object.assign(w, appendTab(w, { id, name: "main.rs" }, "// " + id));
  w.tabs.splice(1, 1);
  const i = (w.sample = w.tabs[1].slot);
  w.drafts[i] = "unsaved";
  w.inputs[i] = "42";
  w.breaks[i] = [1];
  w.rules[i] = "x == 42";
  w.disabledRules[i] = true;
  const restored = restoreWorkspace(structuredClone(snapshot(w)));
  expect(restored.sample).toBe(scratch + 2);
  expect(restored.tabs.map((t) => t.id)).toEqual(["a", "c"]);
  expect(restored.drafts.slice(scratch + 1)).toEqual(["// a", "unsaved"]);
  expect(restored.inputs[0]).toBe("12");
  expect(restored.drafts[0]).toBe("changed");
  expect(restored.inputs.at(-1)).toBe("42");
  expect(restored.breaks.at(-1)).toEqual([1]);
  expect(restored.rules.at(-1)).toBe("x == 42");
  expect(restored.disabledRules.at(-1)).toBe(true);
  expect(restored.tabs[1].saved).toBe("// c");
  expect(() => restoreWorkspace({ version: 0 })).toThrow();
});
it("外部変更時は書き込みを開始しない。保存時は BOM と CRLF を保つ", async () => {
  const original = "\uFEFF// 猫\r\n";
  const {
    tabs: [tab],
  } = appendTab(initialWorkspace(), { name: "a.rs", id: "a" }, original);
  const writer = { write: vi.fn(), close: vi.fn() };
  const file = {
    name: "a.rs",
    getFile: async () => ({
      name: "a.rs",
      arrayBuffer: async () => new TextEncoder().encode(original),
    }),
    createWritable: vi.fn(async () => writer),
  };
  expect(tab.saved).toBe("// 猫\n");
  await expect(writeRust(file, "// x", "old")).rejects.toThrow("外部");
  expect(file.createWritable).not.toHaveBeenCalled();
  await writeRust(file, encodeSource(tab, "// y\n"), original);
  expect(writer.write).toHaveBeenCalledWith("\uFEFF// y\r\n");
  expect(writer.close).toHaveBeenCalledOnce();
});
it("未対応構文の警告はコメント・文字列を無視し UTF-16 位置を維持する", () => {
  const src =
    '/* unsafe /* async */ */ let s=r#"f64 🐈"#; // dbg!\nlet a: f32=0.0; let b: f64=0.0; a.sort_by(f); print!("ok"); let t=format!("{a:?}");';
  expect(
    unsupported(src).map((w) => src.slice(w.offset, w.offset + w.length)),
  ).toEqual(["f32"]);
  expect(
    bindings("let x: i64 = 1; { let x = false; } let z = vec![1];").get("x"),
  ).toBe("i64");
  expect(bindings("fn main(){input!{n:usize, a:[i64;n]}").get("n")).toBe(
    "usize",
  );
  expect(bindings("let a = 1; let b = false;").get("b")).toBe("bool");
});

it.each([
  ["混在", "\uFEFFfn main() {\r\n// 猫\n}\r\n"],
  ["CR", "fn main() {\r// 猫\r}\r"],
])(
  "%s の改行を復元後の保存で保持し、外部の改行変更は検出する",
  async (_, original) => {
    const w = initialWorkspace();
    Object.assign(w, appendTab(w, { name: "a.rs", id: "a" }, original));
    const [tab] = restoreWorkspace(structuredClone(snapshot(w))).tabs;
    expect(tab.saved).toBe("fn main() {\n// 猫\n}\n");
    expect(tab.diskText).toBe(original);
    expect(encodeSource(tab, tab.saved)).toBe(original);
    const edited = encodeSource(tab, tab.saved.replace("猫", "犬"));
    expect(edited).toBe(original.replace("猫", "犬"));
    let disk = original;
    const writer = { write: vi.fn(), close: vi.fn() };
    const file = {
      name: "a.rs",
      getFile: async () => ({
        name: "a.rs",
        arrayBuffer: async () => new TextEncoder().encode(disk),
      }),
      createWritable: vi.fn(async () => writer),
    };
    await writeRust(file, edited, tab.diskText);
    expect(writer.write).toHaveBeenCalledWith(edited);
    disk = original.replace(/\r\n?/g, "\n");
    await expect(writeRust(file, edited, tab.diskText)).rejects.toThrow("外部");
    expect(file.createWritable).toHaveBeenCalledTimes(1);
  },
);

it("旧形式の下書きは保存時の BOM と CRLF から比較用テキストを復元する", () => {
  const w = initialWorkspace();
  Object.assign(w, appendTab(w, { name: "a.rs", id: "a" }, "\uFEFF// old\r\n"));
  w.drafts[w.tabs[0].slot] = "// draft\n";
  const data = snapshot(w);
  data.tabs = [
    { name: "a.rs", id: "a", saved: "// old\n", bom: true, crlf: true },
  ];
  const restored = restoreWorkspace(data);
  expect(restored.tabs[0].diskText).toBe("\uFEFF// old\r\n");
  expect(restored.drafts.at(-1)).toBe("// draft\n");
});

it("CR と LF の間を空行にしても改行が一つに結合されない", () => {
  const {
    tabs: [tab],
  } = appendTab(initialWorkspace(), { name: "a.rs", id: "a" }, "a\rb\nc");
  expect(encodeSource(tab, "a\n\nc").replace(/\r\n?/g, "\n")).toBe("a\n\nc");
});
