import { useSession } from "../store";
import { gif } from "./gif";
export function sampleFrames(steps: number[], limit = 36) {
  if (steps.length <= limit) return steps;
  return Array.from(
    { length: limit },
    (_, i) => steps[Math.round((i * (steps.length - 1)) / (limit - 1))],
  );
}
export async function record(
  kind: "gif" | "webm",
  picture: () => { svg: Blob; width: number; height: number },
  status: (msg: string) => void,
) {
  const { history, step, seek, points, route, animate } = useSession.getState();
  const total = history.events.length;
  const frames = sampleFrames(
    route?.points ?? [...new Set([...points, total])],
  );
  const canvas = document.createElement("canvas");
  canvas.width = 720;
  canvas.height = 404;
  const ctx = canvas.getContext("2d", { willReadFrequently: true })!;
  const encoder = kind === "gif" ? gif(canvas.width, canvas.height) : null;
  let stream: MediaStream | undefined, rec: MediaRecorder | undefined;
  const chunks: Blob[] = [];
  const wait = (ms: number) =>
    new Promise<void>((resolve) => setTimeout(resolve, ms));
  const paint = () =>
    new Promise<void>((resolve) =>
      requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
    );
  try {
    if (!encoder) {
      if (
        typeof MediaRecorder === "undefined" ||
        !MediaRecorder.isTypeSupported("video/webm") ||
        !canvas.captureStream
      )
        throw Error(
          "この環境では WebM を録画できません。GIF を選択してください。",
        );
      stream = canvas.captureStream(12);
      rec = new MediaRecorder(stream, { mimeType: "video/webm" });
      rec.ondataavailable = (e) => {
        if (e.data.size) chunks.push(e.data);
      };
    }
    useSession.setState({ animate: false });
    for (const [i, at] of frames.entries()) {
      status("フレーム " + (i + 1) + " / " + frames.length);
      seek(at);
      await paint();
      const { width, height, svg } = picture();
      const url = URL.createObjectURL(svg);
      try {
        const image = new Image();
        image.src = url;
        await image.decode();
        ctx.fillStyle = "#111622";
        ctx.fillRect(0, 0, 720, 404);
        const ratio = Math.min(710 / width, 362 / height);
        ctx.drawImage(
          image,
          (720 - width * ratio) / 2,
          (368 - height * ratio) / 2,
          width * ratio,
          height * ratio,
        );
        ctx.fillStyle = "#77e7c7";
        ctx.font = "15px monospace";
        ctx.fillText("algovision    " + at + " / " + total, 15, 393);
      } finally {
        URL.revokeObjectURL(url);
      }
      if (encoder) encoder.add(ctx.getImageData(0, 0, 720, 404).data);
      else {
        if (i === 0) rec!.start();
        await wait(250);
      }
    }
    if (encoder) return encoder.finish();
    const recorder = rec!;
    await new Promise<void>((resolve, reject) => {
      recorder.onstop = () => resolve();
      recorder.onerror = () => reject(Error("録画に失敗しました"));
      recorder.stop();
    });
    if (!chunks.length) throw Error("WebM の保存に失敗しました");
    return new Blob(chunks, { type: "video/webm" });
  } finally {
    if (rec?.state === "recording") rec.stop();
    stream?.getTracks().forEach((t) => t.stop());
    seek(step);
    useSession.setState({ animate });
  }
}
