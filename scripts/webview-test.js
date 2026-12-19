// Loaded into the real Tauri WebView on each page load, only in a UI test build.
(async () => {
  if (window.__testStarted) return;
  window.__testStarted = true;
  const find = (selector) => document.querySelector(selector);
  const field = (name) => find('[aria-label="' + name + '"]');
  const errors = [];
  window.addEventListener("error", (e) => errors.push(e.message));
  window.addEventListener("unhandledrejection", (e) =>
    errors.push(String(e.reason)),
  );
  async function wait(label, read) {
    for (let i = 0; i < 200; i++) {
      if (errors.length) throw Error(errors.join(", "));
      const match = read();
      if (match) return match;
      await new Promise((resolve) => setTimeout(resolve, 50));
    }
    throw Error("Timeout waiting for " + label);
  }
  async function click(label) {
    const el = await wait(label, () =>
      [...document.querySelectorAll("button")].find(
        (b) =>
          !b.disabled &&
          b.getClientRects().length &&
          (b.getAttribute("aria-label") === label ||
            b.title === label ||
            b.textContent.trim() === label),
      ),
    );
    el.click();
    await new Promise((resolve) => setTimeout(resolve, 90));
  }
  const loaded = () =>
    wait("example.rs", () =>
      find(".file-scroll .selected")?.textContent.includes("example.rs"),
    );
  const position = (n) =>
    wait("line " + n, () =>
      new RegExp("実行位置\\s*" + n + " 行目").test(find(".status")?.innerText),
    );
  function type(name, value) {
    const el = field(name);
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    ).set.call(el, value);
    el.dispatchEvent(new Event("input", { bubbles: true }));
  }
  function upload(el, files, folder = false) {
    const data = new DataTransfer();
    for (const [name, value] of files) {
      const f = new File([value], name, { type: "text/plain" });
      if (folder)
        Object.defineProperty(f, "webkitRelativePath", {
          value: "fixture/" + name,
        });
      data.items.add(f);
    }
    el.files = data.files;
    el.dispatchEvent(new Event("change", { bubbles: true }));
  }
  const source =
    'fn twice(x:i64)->i64 {\n    x*2\n}\nfn main(){\n    let a=3;\n    let b=twice(a);\n    println!("{b}");\n}';
  const finish = (success, detail) =>
    window.__TAURI_INTERNALS__.invoke("ui_test_result", { success, detail });
  try {
    if (!sessionStorage.getItem("restore")) {
      await wait("initial execution", () =>
        find('button[title="最後に進む"]:enabled'),
      );
      await click("デバッグ");
      upload(await wait("file input", () => find(".files input[type=file]")), [
        ["example.rs", source],
      ]);
      await loaded();
      await click("先頭から実行 (F5)");
      await click("最後に進む");
      await click("最初に戻る");
      await click("ステップイン");
      await position(5);
      await click("ステップオーバー");
      await position(6);
      await click("値変更");
      await wait("replacement", () => field("変更後の値"));
      type("変更後の値", "8");
      await click("変更して再実行");
      await wait(
        "6 -> 16",
        () =>
          [...document.querySelectorAll(".output-pair pre")]
            .map((e) => e.textContent.trim())
            .join(",") === "6,16",
      );
      await click("元の実行に戻る");
      await click("ステップイン");
      await position(2);
      await click("ステップアウト");
      await click("ステップオーバー");
      await position(7);
      await click("テストケース");
      await wait("problem name", () => field("新しい問題名"));
      type("新しい問題名", "test-42");
      await click("作成・切替");
      await wait(
        "problem selection",
        () => field("保存先の問題")?.value === "test-42",
      );
      upload(field("入出力ファイル"), [
        ["one.in", ""],
        ["one.out", "6"],
        ["two.in", ""],
        ["two.out", "0"],
      ]);
      await wait("import", () =>
        find(".cases")?.innerText.includes("2 件を読み込みました"),
      );
      await click("一括実行");
      await wait(
        "AC and WA",
        () =>
          find('.case-list [data-status="WA"]') &&
          find('.case-list [data-status="AC"]'),
      );
      await click("テストケースを閉じる");
      await click("テストケース");
      await click("失敗のみ再実行（1）");
      await wait("retry", () =>
        find(".cases")?.innerText.includes("1 件を再実行しました"),
      );
      await click("テストケースを閉じる");
      sessionStorage.setItem("restore", "1");
      location.reload();
      return;
    }
    await loaded();
    await click("テストケース");
    await wait(
      "restored cases",
      () =>
        field("保存先の問題")?.value === "test-42" &&
        find(".case-list")?.innerText.includes("two"),
    );
    await click("テストケースを閉じる");
    await click("互換性");
    const folder = await wait("directory", () => field("測定フォルダー"));
    for (const count of [1, 2]) {
      upload(
        folder,
        [
          ["a.rs", source],
          ["a.out", "6\n"],
        ],
        true,
      );
      await wait(
        "scan " + count,
        () =>
          document.querySelectorAll(".compat-trend span").length === count &&
          find(".compat-results")?.innerText.includes("出力一致"),
      );
    }
    await click("閉じる");
    await click("新規タブ (Ctrl+N)");
    await wait("untitled tab", () =>
      find(".file-scroll .selected")?.textContent.includes("untitled-"),
    );

    if (await window.__TAURI_INTERNALS__.invoke("ui_test_picker")) {
      let cancelled = false;
      const observer = new MutationObserver(() => {
        if (find(".file-notice")?.textContent.includes("キャンセル"))
          cancelled = true;
      });
      observer.observe(document.body, {
        subtree: true,
        childList: true,
        characterData: true,
      });
      for (let i = 0; i < 600 && !cancelled; i++)
        await new Promise((resolve) => setTimeout(resolve, 50));
      observer.disconnect();
      if (!cancelled) throw Error("Native dialog did not cancel first save");
    }
    // Only replace the interactive picker. WebView2 writes a real file in the
    // isolated profile so permission, readback and overwrite checks still run.
    const root = await navigator.storage.getDirectory();
    const handle = await root.getFileHandle("first.rs", { create: true });
    const copy = await root.getFileHandle("copy.rs", { create: true });
    const originalPicker = window.showSaveFilePicker;
    let picks = 0;
    window.showSaveFilePicker = async ({ suggestedName }) => {
      picks++;
      if (!suggestedName.endsWith(".rs")) throw Error("Missing Rust filename");
      if (picks === 1) throw new DOMException("Cancelled", "AbortError");
      return picks === 3 ? copy : handle;
    };
    async function saveKey(key, shiftKey = false) {
      const event = new KeyboardEvent("keydown", {
        bubbles: true,
        cancelable: true,
        ctrlKey: true,
        shiftKey,
        key,
        code: "KeyS",
      });
      find(".monaco-editor").dispatchEvent(event);
      if (!event.defaultPrevented)
        throw Error("Unclaimed Ctrl+S (" + key + ")");
      // Give React a turn to clear the previous completion message.
      await new Promise((resolve) => setTimeout(resolve, 0));
    }
    try {
      await saveKey("Process");
      await wait("cancel save", () =>
        find(".file-notice")?.textContent.includes("キャンセル"),
      );
      if (!find(".file-scroll .selected").textContent.includes("untitled-"))
        throw Error("Cancelled save changed tab");
      await saveKey("s");
      await wait("first save", () =>
        find(".file-scroll .selected")?.textContent.includes("first.rs"),
      );
      if (!(await (await handle.getFile()).text()).includes("fn main()"))
        throw Error("Rust source missing");
      await saveKey("s");
      await wait(
        "overwrite",
        () =>
          !find('button[title="保存 (Ctrl+S)"]').disabled &&
          find(".file-notice")?.textContent.includes("保存しました"),
      );
      if (picks !== 2) throw Error("Overwrite reopened picker");
      await saveKey("S", true);
      await wait(
        "save as",
        () =>
          picks === 3 &&
          find(".file-scroll .selected")?.textContent.includes("copy.rs"),
      );
    } finally {
      window.showSaveFilePicker = originalPicker;
    }
    await finish(
      true,
      "PASS stepping, value change, import, retry, restore, compatibility history and first save",
    );
  } catch (e) {
    await finish(
      false,
      String(e) + "\n" + document.body.innerText.slice(0, 1200),
    );
  }
})();
