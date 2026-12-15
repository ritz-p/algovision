import { build } from "esbuild";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
export default defineConfig({
  plugins: [
    react(),
    {
      name: "standalone-replay",
      resolveId(id) {
        if (id === "virtual:replay") return "\0virtual:replay";
      },
      async load(id) {
        if (id !== "\0virtual:replay") return;
        const out = await build({
          entryPoints: ["src/studio/Replay.tsx"],
          bundle: true,
          write: false,
          outdir: "replay",
          format: "iife",
          platform: "browser",
          minify: true,
          jsx: "automatic",
          target: "es2022",
          loader: { ".rs": "text" },
          define: { "process.env.NODE_ENV": '"production"' },
          metafile: true,
        });
        for (const file of Object.keys(out.metafile.inputs))
          if (file.startsWith("src/") || file.startsWith("examples/"))
            this.addWatchFile(file.split("?")[0]);
        const asset = (ext: string) =>
          out.outputFiles.find((f) => f.path.endsWith(ext))!.text;
        return (
          "export default " +
          JSON.stringify({ js: asset(".js"), css: asset(".css") })
        );
      },
    },
  ],
  clearScreen: false,
  server: { watch: { ignored: ["**/src-tauri/**", "**/target/**"] } },
});
