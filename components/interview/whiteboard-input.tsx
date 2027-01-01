"use client";

import * as React from "react";
import { readDrawingAction } from "@/app/interview/ai/actions";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";

/** 서버·Server Action 상한 (lib/interview/ai-api.ts 와 같다). */
const MAX_DRAWING_CHARS = 4000;
const MAX_IMAGE_BASE64 = 900_000;
const MAX_SIDE = 1600;
const CANVAS_W = 800;
const CANVAS_H = 600;

type Source = "photo" | "pen" | "text";

/**
 * 그림을 JPEG 로 다시 그려 base64 로 만든다. 다시 그리므로 EXIF(위치·기기)가 지워지고, 긴 변을 줄여
 * Server Action 본문 상한 안에 든다. createImageBitmap 의 imageOrientation 으로 사진 회전은 살린다.
 */
async function toJpegBase64(source: Blob | HTMLCanvasElement): Promise<string> {
  const bitmap = source instanceof Blob ? await createImageBitmap(source, { imageOrientation: "from-image" }) : source;
  const w0 = bitmap.width;
  const h0 = bitmap.height;
  for (const [side, quality] of [
    [MAX_SIDE, 0.85],
    [1280, 0.8],
    [1024, 0.75],
    [800, 0.7],
  ] as const) {
    const scale = Math.min(1, side / Math.max(w0, h0));
    const c = document.createElement("canvas");
    c.width = Math.max(1, Math.round(w0 * scale));
    c.height = Math.max(1, Math.round(h0 * scale));
    const ctx = c.getContext("2d");
    if (!ctx) throw new Error("canvas unavailable");
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, c.width, c.height);
    ctx.drawImage(bitmap, 0, 0, c.width, c.height);
    const b64 = c.toDataURL("image/jpeg", quality).split(",")[1] ?? "";
    if (b64.length <= MAX_IMAGE_BASE64) return b64;
  }
  throw new Error("image too large");
}

/** 펜·지우개·되돌리기만 있는 최소 캔버스 (오너 결정 3). */
/** `onChange`: 획·되돌리기마다. 읽은 뒤 그림이 바뀌면 판독을 버리게 한다. */
function PenCanvas({ canvasRef, onChange }: { canvasRef: React.RefObject<HTMLCanvasElement | null>; onChange: () => void }) {
  const [tool, setTool] = React.useState<"pen" | "eraser">("pen");
  const undo = React.useRef<ImageData[]>([]);
  const drawing = React.useRef(false);
  const [undoCount, setUndoCount] = React.useState(0);

  React.useEffect(() => {
    const ctx = canvasRef.current?.getContext("2d");
    if (!ctx) return;
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, 0, CANVAS_W, CANVAS_H);
  }, [canvasRef]);

  function point(e: React.PointerEvent<HTMLCanvasElement>) {
    const r = e.currentTarget.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * CANVAS_W, y: ((e.clientY - r.top) / r.height) * CANVAS_H };
  }

  function down(e: React.PointerEvent<HTMLCanvasElement>) {
    const ctx = e.currentTarget.getContext("2d");
    if (!ctx) return;
    e.currentTarget.setPointerCapture(e.pointerId);
    undo.current = [...undo.current.slice(-19), ctx.getImageData(0, 0, CANVAS_W, CANVAS_H)];
    setUndoCount(undo.current.length);
    onChange();
    drawing.current = true;
    const p = point(e);
    ctx.beginPath();
    ctx.moveTo(p.x, p.y);
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    ctx.strokeStyle = tool === "pen" ? "#0f172a" : "#fff";
    ctx.lineWidth = tool === "pen" ? 3 : 24;
  }

  function move(e: React.PointerEvent<HTMLCanvasElement>) {
    if (!drawing.current) return;
    const ctx = e.currentTarget.getContext("2d");
    const p = point(e);
    ctx?.lineTo(p.x, p.y);
    ctx?.stroke();
  }

  function back() {
    const ctx = canvasRef.current?.getContext("2d");
    const last = undo.current.pop();
    if (ctx && last) ctx.putImageData(last, 0, 0);
    setUndoCount(undo.current.length);
    onChange();
  }

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap gap-2" role="group" aria-label="캔버스 도구">
        <Button type="button" size="sm" variant={tool === "pen" ? "primary" : "outline"} aria-pressed={tool === "pen"} onClick={() => setTool("pen")}>
          펜
        </Button>
        <Button type="button" size="sm" variant={tool === "eraser" ? "primary" : "outline"} aria-pressed={tool === "eraser"} onClick={() => setTool("eraser")}>
          지우개
        </Button>
        <Button type="button" size="sm" variant="outline" disabled={undoCount === 0} onClick={back} data-testid="wb-undo">
          되돌리기
        </Button>
      </div>
      <canvas
        ref={canvasRef}
        width={CANVAS_W}
        height={CANVAS_H}
        className="block w-full touch-none rounded-lg border border-slate-300 bg-white"
        style={{ aspectRatio: `${CANVAS_W} / ${CANVAS_H}` }}
        aria-label="화이트보드 캔버스"
        data-testid="wb-canvas"
        onPointerDown={down}
        onPointerMove={move}
        onPointerUp={() => (drawing.current = false)}
        onPointerCancel={() => (drawing.current = false)}
      />
    </div>
  );
}

/**
 * 화이트보드 답 (docs/AI_INTERVIEWER.md §5.4). 사진·캔버스를 판독하면 그 글을 보여 주고, 오너가 고칠 수 있다.
 * 면접은 **고친 글**과 설명만 쓴다. 판독은 질문 근거로만 쓰이고 점수는 설명·꼬리질문 답의 인용으로만 난다.
 * 그림 없이 설명만 적는 경로도 있다 (비전 품질이 나빠도 기능이 남는다).
 */
export function WhiteboardInput({
  cardId,
  busy,
  onStart,
}: {
  cardId: string;
  busy: boolean;
  onStart: (drawing: string | null, explanation: string) => void;
}) {
  const [source, setSource] = React.useState<Source>("photo");
  const [file, setFile] = React.useState<File | null>(null);
  const [reading, setReading] = React.useState(false);
  const [summary, setSummary] = React.useState<string | null>(null);
  const [explanation, setExplanation] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);
  const canvasRef = React.useRef<HTMLCanvasElement | null>(null);
  const summaryRef = React.useRef<HTMLTextAreaElement | null>(null);
  /** 입력이 바뀔 때마다 오른다. 판독 응답이 왔을 때 값이 다르면 그 응답은 지난 그림의 것이라 버린다. */
  const generation = React.useRef(0);
  const [focusSummary, setFocusSummary] = React.useState(false);

  React.useEffect(() => {
    if (focusSummary) summaryRef.current?.focus();
  }, [focusSummary]);

  function inputChanged() {
    generation.current += 1;
    setSummary(null);
    setFocusSummary(false);
    setReading(false);
  }

  async function read() {
    const gen = generation.current;
    setError(null);
    setReading(true);
    try {
      const src = source === "photo" ? file : canvasRef.current;
      if (!src) return setError("사진을 고르세요.");
      const image = await toJpegBase64(src).catch(() => null);
      if (!image) return setError("그림을 줄이지 못했습니다. 다른 사진을 고르세요.");
      const r = await readDrawingAction(cardId, image).catch(() => ({ ok: false as const, message: "응답을 받지 못했습니다. 다시 시도하세요." }));
      if (gen !== generation.current) return; // 읽는 동안 그림이 바뀌었다
      if (!r.ok) return setError(r.message);
      setSummary(r.drawingSummary);
      setFocusSummary(true);
    } finally {
      if (gen === generation.current) setReading(false);
    }
  }

  const drawing = source === "text" ? null : summary?.trim() || null;
  const canStart = !busy && !reading && explanation.trim().length > 0 && (source === "text" || drawing !== null) && [...(summary ?? "")].length <= MAX_DRAWING_CHARS;

  return (
    <div className="space-y-3 [overflow-wrap:anywhere]" data-testid="wb-input">
      <div className="flex flex-wrap gap-2" role="group" aria-label="그림 입력 방법">
        {(
          [
            ["photo", "사진"],
            ["pen", "직접 그리기"],
            ["text", "설명만"],
          ] as const
        ).map(([s, label]) => (
          <Button
            key={s}
            type="button"
            size="sm"
            variant={source === s ? "primary" : "outline"}
            aria-pressed={source === s}
            onClick={() => {
              setSource(s);
              inputChanged();
              setError(null);
            }}
            data-testid={`wb-source-${s}`}
          >
            {label}
          </Button>
        ))}
      </div>

      {source === "photo" && (
        <div className="space-y-1">
          <label htmlFor="wb-photo" className="text-xs text-slate-600">
            종이·화이트보드 사진 (위치 정보는 지우고 줄여서 보냅니다. 원본은 저장하지 않습니다)
          </label>
          <input
            id="wb-photo"
            type="file"
            accept="image/*"
            capture="environment"
            className="block w-full text-sm"
            onChange={(e) => {
              setFile(e.target.files?.[0] ?? null);
              inputChanged();
            }}
            data-testid="wb-photo"
          />
        </div>
      )}
      {source === "pen" && <PenCanvas canvasRef={canvasRef} onChange={inputChanged} />}

      {source !== "text" && (
        <Button type="button" variant="outline" disabled={reading || busy || (source === "photo" && !file)} onClick={() => void read()} data-testid="wb-read">
          {reading ? "그림을 읽는 중… (1분 안팎)" : "그림 읽기"}
        </Button>
      )}
      <p role="status" className="sr-only">
        {reading ? "그림을 읽는 중입니다." : summary !== null ? "판독을 받았습니다. 아래에서 고칠 수 있습니다." : ""}
      </p>
      {error && (
        <p role="alert" className="text-sm text-rose-700" data-testid="wb-error">
          {error}
        </p>
      )}

      {summary !== null && source !== "text" && (
        <div className="space-y-1">
          <label htmlFor="wb-summary" className="text-xs font-semibold text-slate-700">
            모델이 읽은 그림 — 다르게 읽었으면 고치세요. 면접관은 이 글만 봅니다 (점수 근거로는 쓰지 않습니다)
          </label>
          <Textarea ref={summaryRef} id="wb-summary" value={summary} onChange={(e) => setSummary(e.target.value)} rows={6} data-testid="wb-summary" />
          <p className="text-xs text-slate-500">
            {[...summary].length}/{MAX_DRAWING_CHARS}자
          </p>
        </div>
      )}

      <div className="space-y-1">
        <label htmlFor="wb-explanation" className="text-xs font-semibold text-slate-700">
          설명 — 점수는 이 설명과 꼬리질문 답으로만 매깁니다
        </label>
        <Textarea id="wb-explanation" value={explanation} onChange={(e) => setExplanation(e.target.value)} rows={5} data-testid="wb-explanation" />
      </div>

      <Button type="button" variant="primary" disabled={!canStart} onClick={() => onStart(drawing, explanation.trim())} data-testid="wb-start">
        {busy ? "시작하는 중…" : "이 그림으로 면접 시작"}
      </Button>
    </div>
  );
}
