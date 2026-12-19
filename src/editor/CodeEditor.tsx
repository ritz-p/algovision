import { markerMessage } from "./diagnosis";
import { useEffect, useRef } from "react";
import * as monaco from "monaco-editor/esm/vs/editor/editor.api";
import "monaco-editor/esm/vs/basic-languages/rust/rust.contribution";
import "monaco-editor/esm/vs/editor/contrib/find/browser/findController.js";
import "monaco-editor/esm/vs/editor/contrib/bracketMatching/browser/bracketMatching.js";
import "monaco-editor/esm/vs/editor/contrib/suggest/browser/suggestController.js";
import "monaco-editor/esm/vs/editor/contrib/snippet/browser/snippetController2.js";
import "monaco-editor/esm/vs/editor/contrib/hover/browser/hoverContribution.js";
import { bindings, snippets, unsupported } from "./assistance";
import Worker from "monaco-editor/esm/vs/editor/editor.worker?worker";
import { useSession } from "../store";

self.MonacoEnvironment = { getWorker: () => new Worker() };
monaco.editor.defineTheme("vision", {
  base: "vs-dark",
  inherit: true,
  rules: [
    { token: "keyword", foreground: "C495FF" },
    { token: "number", foreground: "FFBD86" },
    { token: "string", foreground: "9EDCAF" },
    { token: "comment", foreground: "7889A6" },
    { token: "identifier", foreground: "BAD6FA" },
    { token: "delimiter", foreground: "98A9C6" },
    { token: "type.identifier", foreground: "65DDCB" },
  ],
  colors: {
    "editor.background": "#10131b",
    "editor.foreground": "#dce4f4",
    "editorLineNumber.foreground": "#56627B",
    "editorLineNumber.activeForeground": "#d9dfef",
    "editor.lineHighlightBackground": "#161c28",
    "editorIndentGuide.background1": "#222b3a",
    "editorCursor.foreground": "#66dfc3",
    "editor.selectionBackground": "#2d4367",
  },
});
monaco.languages.registerCompletionItemProvider("rust", {
  triggerCharacters: ["."],
  provideCompletionItems(model, p) {
    const word = model.getWordUntilPosition(p);
    const range = new monaco.Range(
      p.lineNumber,
      word.startColumn,
      p.lineNumber,
      p.column,
    );
    const before = model
      .getValue()
      .slice(0, model.getOffsetAt(p) - word.word.length);
    const members = before.endsWith(".");
    const choices = members
      ? [
          "len",
          "sort",
          "sort_unstable",
          "dedup",
          "reverse",
          "abs",
          "iter",
          "clone",
          "push",
          "pow",
          "abs_diff",
        ].map((n) => [
          n,
          n + "(" + (["push", "pow", "abs_diff"].includes(n) ? "$1" : "") + ")",
          "Rust サブセット",
        ])
      : snippets;
    return {
      suggestions: [
        ...choices.map(([label, insertText, detail]) => ({
          range,
          label,
          insertText,
          detail,
          kind: monaco.languages.CompletionItemKind.Snippet,
          insertTextRules:
            monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
        })),
        ...(members
          ? []
          : Array.from(bindings(before), ([label, detail]) => ({
              range,
              label,
              detail,
              insertText: label,
              kind: monaco.languages.CompletionItemKind.Variable,
            }))),
      ],
    };
  },
});
monaco.languages.registerHoverProvider("rust", {
  provideHover(model, p) {
    const word = model.getWordAtPosition(p);
    if (!word) return;
    const s = useSession.getState();
    const v = s.history.at(s.step).vars.findLast((v) => v.name === word.word);
    const prefix = model
      .getValue()
      .slice(0, model.getOffsetAt(p) + word.endColumn - p.column);
    const declaration =
      /\blet\s+(?:mut\s+)?\w+$/.test(prefix) ||
      /^\s*:(?!:)/.test(
        model.getLineContent(p.lineNumber).slice(word.endColumn - 1),
      );
    const declared = bindings(
      declaration
        ? prefix +
            model
              .getLineContent(p.lineNumber)
              .slice(word.endColumn - 1)
              .split(";")[0]
        : prefix,
    ).get(word.word);
    const info = [
      declared ? "宣言から推定　" + declared : "",
      v ? "再生位置の同名変数　" + v.type : "",
    ].filter(Boolean);
    if (info.length)
      return {
        contents: info.map((value) => ({
          value: "\u0060" + value.replaceAll("\u0060", "") + "\u0060",
        })),
      };
  },
});
let live: monaco.editor.IStandaloneCodeEditor | undefined;
export function currentLine() {
  return live?.getPosition()?.lineNumber ?? 1;
}
export function find() {
  void live?.getAction("actions.find")?.run();
}
export function CodeEditor({
  line,
  onCursor,
}: {
  line?: number;
  onCursor: (s: string) => void;
}) {
  const host = useRef<HTMLDivElement>(null);
  const markers = useRef<monaco.editor.IEditorDecorationsCollection | null>(
    null,
  );
  const { source, edit, font, error, breaks, sample } = useSession();
  const decorations = useRef<monaco.editor.IEditorDecorationsCollection | null>(
    null,
  );
  useEffect(() => {
    if (!host.current) return;
    const editor = monaco.editor.create(host.current, {
      value: useSession.getState().source,
      language: "rust",
      theme: "vision",
      automaticLayout: true,
      minimap: { enabled: false },
      scrollBeyondLastLine: false,
      folding: false,
      glyphMargin: true,
      lineNumbersMinChars: 2,
      lineDecorationsWidth: 14,
      renderLineHighlight: "none",
      overviewRulerLanes: 0,
      hideCursorInOverviewRuler: true,
      scrollbar: { verticalScrollbarSize: 7, horizontalScrollbarSize: 7 },
      fontFamily: 'Consolas, "Cascadia Mono", monospace',
      tabSize: 4,
      padding: { top: 17 },
      bracketPairColorization: { enabled: true },
      stickyScroll: { enabled: false },
      contextmenu: false,
      quickSuggestions: { other: true, comments: false, strings: false },
      wordBasedSuggestions: "off",
      unicodeHighlight: { nonBasicASCII: false },
    });
    live = editor;
    markers.current = editor.createDecorationsCollection();
    editor.onMouseDown((e) => {
      const { type, position } = e.target;
      if (position && e.event.altKey) {
        editor.setPosition(position);
        useSession.getState().inspectHistory({ line: position.lineNumber });
        return;
      }
      if (
        position &&
        (type === monaco.editor.MouseTargetType.GUTTER_GLYPH_MARGIN ||
          type === monaco.editor.MouseTargetType.GUTTER_LINE_NUMBERS)
      )
        useSession.getState().toggleBreak(position.lineNumber);
    });
    editor.addCommand(monaco.KeyCode.F9, () =>
      useSession.getState().toggleBreak(editor.getPosition()?.lineNumber ?? 1),
    );
    decorations.current = editor.createDecorationsCollection();
    editor.onDidChangeModelContent((e) => {
      // setValue and model teardown can emit a flush while another tab is active.
      if (
        e.isFlush ||
        live !== editor ||
        useSession.getState().sample !== sample
      )
        return;
      const moved = markers.current?.getRanges().map((r) => r.startLineNumber);
      edit(editor.getValue());
      if (moved?.length) {
        const { sample, breaks } = useSession.getState();
        useSession.setState({
          breaks: breaks.map((b, i) =>
            i === sample ? [...new Set(moved)] : b,
          ),
        });
      }
    });
    editor.onDidChangeCursorPosition(({ position: p }) =>
      onCursor("行 " + p.lineNumber + "  列 " + p.column),
    );
    editor.addCommand(
      monaco.KeyCode.F5,
      () => void useSession.getState().run(),
    );
    editor.addCommand(monaco.KeyMod.Shift | monaco.KeyCode.F5, () =>
      useSession.getState().stop(),
    );
    return () => {
      live = undefined;
      const model = editor.getModel();
      editor.dispose();
      model?.dispose();
    };
  }, [edit, onCursor, sample]);
  useEffect(() => {
    if (live && live.getValue() !== source) live.setValue(source);
  }, [source]);
  useEffect(() => {
    markers.current?.set(
      breaks[sample].map((line) => ({
        range: new monaco.Range(line, 1, line, 1),
        options: {
          isWholeLine: true,
          stickiness:
            monaco.editor.TrackedRangeStickiness.NeverGrowsWhenTypingAtEdges,
          glyphMarginClassName: "break-dot",
          glyphMarginHoverMessage: { value: "ブレークポイントを解除（F9）" },
          className: "break-line",
        },
      })),
    );
  }, [breaks, sample, source]);
  useEffect(() => {
    live?.updateOptions({
      fontSize: font,
      lineHeight: Math.round(font * 1.66),
    });
  }, [font]);
  useEffect(() => {
    decorations.current?.set(
      line
        ? [
            {
              range: new monaco.Range(line, 1, line, 1),
              options: {
                isWholeLine: true,
                className: "execution-line",
                glyphMarginClassName: "execution-arrow",
                lineNumberClassName: "execution-num",
              },
            },
          ]
        : [],
    );
    if (
      line &&
      (!live?.hasTextFocus() ||
        useSession.getState().playing ||
        useSession.getState().stoppedAt)
    )
      live?.revealLineInCenterIfOutsideViewport(line);
  }, [line]);
  useEffect(() => {
    const model = live?.getModel();
    if (!model) return;
    monaco.editor.setModelMarkers(
      model,
      "algovision",
      error
        ? [
            {
              severity: monaco.MarkerSeverity.Error,
              message: markerMessage(error.message),
              startLineNumber: error.line,
              endLineNumber: error.line,
              startColumn: error.column,
              endColumn: error.column + 1,
            },
          ]
        : [],
    );
    if (error && !live?.hasTextFocus())
      live?.revealLineInCenterIfOutsideViewport(error.line);
  }, [error]);
  useEffect(() => {
    const model = live?.getModel();
    if (!model) return;
    const timer = setTimeout(() => {
      if (model.isDisposed()) return;
      monaco.editor.setModelMarkers(
        model,
        "subset",
        unsupported(source).map((w) => {
          const p = model.getPositionAt(w.offset),
            q = model.getPositionAt(w.offset + w.length);
          return {
            severity: monaco.MarkerSeverity.Warning,
            message: w.message,
            startLineNumber: p.lineNumber,
            startColumn: p.column,
            endLineNumber: q.lineNumber,
            endColumn: q.column,
          };
        }),
      );
    }, 180);
    return () => clearTimeout(timer);
  }, [source]);
  return <div className="editor" ref={host} />;
}
