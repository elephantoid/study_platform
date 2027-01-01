"use client";

import * as React from "react";
import { Button } from "@/components/ui/button";

/** 서버 상한은 10분 30초 (docs/API.md §8.4). 인코더 지연·타이머 늦음을 감안해 10초 일찍 멈춘다. */
export const MAX_RECORD_SECONDS = 620;
/**
 * 녹음 형식 후보 (docs/AI_INTERVIEWER.md §5.5 모바일 제약 3): Chrome·Android 는 webm/opus, iOS Safari 는 mp4.
 * 32 kbps 면 10분이 약 2.4 MB 다. 서버는 원본을 그대로 whisper-server(`--convert`)로 넘긴다.
 */
const TYPES = ["audio/webm;codecs=opus", "audio/mp4", "audio/ogg;codecs=opus", "audio/webm"];

/**
 * 녹음을 못 하는 이유. 없으면 "". 마이크는 보안 컨텍스트(HTTPS·localhost)에서만 열린다 (§5.5 모바일 제약 1):
 * 폰에서 http://192.168.x.x 로 들어오면 getUserMedia 가 없다.
 */
export function recordingBlocker(): string {
  if (!window.isSecureContext) {
    return "녹음은 HTTPS(또는 이 Mac 의 localhost)에서만 됩니다. 키보드의 🎤 받아쓰기로 글 발표를 하세요.";
  }
  if (!navigator.mediaDevices?.getUserMedia || typeof MediaRecorder === "undefined") {
    return "이 브라우저는 녹음을 지원하지 않습니다. 글로 발표하세요.";
  }
  return "";
}

export function clock(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

type Phase = "idle" | "starting" | "recording" | "paused" | "stopping" | "recorded";
export type Recording = { blob: Blob; seconds: number };

const PHASE_LABEL: Record<Phase, string> = {
  idle: "준비되면 녹음을 시작하세요. 녹음은 서버가 전사만 하고 저장하지 않습니다.",
  starting: "마이크를 여는 중…",
  recording: "녹음 중",
  paused: "일시정지",
  stopping: "녹음을 마무리하는 중…",
  recorded: "녹음됨 — 들어 보고 제출하세요.",
};

/**
 * 발표 녹음. 화면이 꺼지거나 다른 앱으로 가면(iOS 는 그때 녹음이 멈춘다, §5.5 모바일 제약 2) 녹음을 일시정지해
 * 그때까지를 보존하고 "이어서 / 여기까지" 를 고르게 한다. 녹음기 하나를 pause·resume 하므로 파일은 늘 하나다
 * (녹음기 두 개의 webm·mp4 를 이어 붙이면 올바른 파일이 아니다). 녹음 중에는 Screen Wake Lock 을 잡는다.
 * OS 가 마이크를 가져가 녹음기가 끝나 버리면 그때까지를 "녹음됨" 으로 둔다 (1초 단위로 조각을 받으므로
 * 잃는 것은 마지막 1초 안쪽이다).
 *
 * 비동기(마이크 허락·Wake Lock)가 끝났을 때 그 녹음이 아직 현재인지는 `take` 번호로 확인한다: 화면을 떠났거나
 * 새로 시작했으면 늦게 온 마이크·Wake Lock 을 바로 놓는다.
 */
export function TalkRecorder({ targetMinutes, disabled, onSubmit }: { targetMinutes: number; disabled: boolean; onSubmit: (r: Recording) => void }) {
  const [phase, setPhase] = React.useState<Phase>("idle");
  const [elapsed, setElapsed] = React.useState(0);
  const [error, setError] = React.useState("");
  const [notice, setNotice] = React.useState("");
  const [recording, setRecording] = React.useState<(Recording & { url: string }) | null>(null);

  const recorder = React.useRef<MediaRecorder | null>(null);
  const stream = React.useRef<MediaStream | null>(null);
  const chunks = React.useRef<Blob[]>([]);
  /** 마지막 시작·재개 시각(performance.now)과, 그 전까지 녹음한 밀리초. */
  const since = React.useRef(0);
  const before = React.useRef(0);
  const userStopped = React.useRef(false);
  const lock = React.useRef<WakeLockSentinel | null>(null);
  const phaseRef = React.useRef<Phase>("idle");
  const urlRef = React.useRef("");
  /** 녹음 시도 번호. 화면을 떠나면 -1. */
  const take = React.useRef(0);

  const go = React.useCallback((p: Phase) => {
    phaseRef.current = p;
    setPhase(p);
  }, []);

  /** 지금까지 녹음한 밀리초 (녹음 중일 때만 시계가 간다). */
  const ms = React.useCallback(() => before.current + (phaseRef.current === "recording" ? performance.now() - since.current : 0), []);

  const unlockScreen = React.useCallback(() => {
    void lock.current?.release().catch(() => undefined);
    lock.current = null;
  }, []);

  const lockScreen = React.useCallback(async () => {
    const mine = take.current;
    let sentinel: WakeLockSentinel | null = null;
    try {
      sentinel = (await navigator.wakeLock?.request("screen")) ?? null;
    } catch {
      return; // 배터리 절약 모드 등: 녹음은 그대로 한다
    }
    // 기다리는 사이 일시정지·정지·새 녹음·화면 떠남이 있었으면 바로 놓는다.
    if (!sentinel || take.current !== mine || phaseRef.current !== "recording") {
      void sentinel?.release().catch(() => undefined);
      return;
    }
    void lock.current?.release().catch(() => undefined);
    lock.current = sentinel;
  }, []);

  const releaseMic = React.useCallback(() => {
    stream.current?.getTracks().forEach((t) => t.stop());
    stream.current = null;
  }, []);

  /** 녹음기가 끝났을 때 (정지·트랙 종료·오류): 마이크를 놓고 그때까지를 파일로. 한 녹음에 한 번. */
  const finalize = React.useCallback(
    (rec: MediaRecorder, failed: boolean) => {
      if (recorder.current !== rec) return;
      recorder.current = null;
      if (!userStopped.current && phaseRef.current === "recording") before.current = ms();
      releaseMic();
      unlockScreen();
      if (take.current < 0) return; // 화면을 떠났다
      const blob = new Blob(chunks.current, { type: rec.mimeType || chunks.current[0]?.type || "audio/webm" });
      chunks.current = [];
      const seconds = before.current / 1000;
      if (blob.size === 0) {
        go("idle");
        setElapsed(0);
        setError(failed ? "녹음기가 시작하지 못했습니다. 다시 녹음하거나 글로 발표하세요." : "녹음된 소리가 없습니다. 다시 녹음하세요.");
        return;
      }
      if (failed) setNotice("녹음기에 오류가 나서 멈췄습니다. 여기까지 보존했으니 제출하거나 다시 녹음하세요.");
      else if (!userStopped.current) setNotice("녹음이 중단되었습니다 (다른 앱이 마이크를 가져감 등). 여기까지 보존했으니 제출하거나 다시 녹음하세요.");
      const url = URL.createObjectURL(blob);
      urlRef.current = url;
      setRecording({ blob, seconds, url });
      setElapsed(seconds);
      go("recorded");
    },
    [go, ms, releaseMic, unlockScreen],
  );

  const stop = React.useCallback(() => {
    const rec = recorder.current;
    if (!rec || rec.state === "inactive" || phaseRef.current === "stopping") return;
    before.current = ms();
    userStopped.current = true;
    go("stopping"); // 시계를 멈춘다: onstop 까지 시간을 더 세지 않는다
    rec.stop(); // onstop 이 파일을 만든다
  }, [go, ms]);

  const pause = React.useCallback(() => {
    const rec = recorder.current;
    if (!rec || rec.state !== "recording") return;
    before.current = ms();
    rec.pause();
    rec.requestData();
    go("paused");
    unlockScreen();
  }, [go, ms, unlockScreen]);

  // 녹음 중 시계와 자동 정지.
  React.useEffect(() => {
    if (phase !== "recording") return;
    const id = window.setInterval(() => {
      const t = ms();
      setElapsed(t / 1000);
      if (t >= MAX_RECORD_SECONDS * 1000) {
        stop();
        setNotice(`최대 길이(${clock(MAX_RECORD_SECONDS)})에 닿아 녹음을 멈췄습니다.`);
      }
    }, 250);
    return () => window.clearInterval(id);
  }, [phase, ms, stop]);

  // 화면이 가려지면 일시정지 (가려지면 브라우저가 Wake Lock 도 놓는다).
  React.useEffect(() => {
    const onVisibility = () => {
      if (document.hidden && phaseRef.current === "recording") {
        pause();
        setNotice("화면이 꺼지거나 다른 앱으로 가서 녹음을 일시정지했습니다. 이어서 녹음하거나 여기까지 제출하세요.");
      }
    };
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, [pause]);

  // 화면을 떠나면 마이크·Wake Lock·미리듣기 URL 을 놓는다. 마이크 허락을 기다리는 중이면 그 결과도 버린다.
  React.useEffect(
    () => () => {
      take.current = -1;
      const rec = recorder.current;
      if (rec && rec.state !== "inactive") rec.stop();
      releaseMic();
      unlockScreen();
      if (urlRef.current) URL.revokeObjectURL(urlRef.current);
    },
    [releaseMic, unlockScreen],
  );

  function discard() {
    if (urlRef.current) URL.revokeObjectURL(urlRef.current);
    urlRef.current = "";
    setRecording(null);
    setElapsed(0);
    setNotice("");
    go("idle");
  }

  async function start() {
    discard();
    setError("");
    go("starting");
    const mine = ++take.current;
    let s: MediaStream;
    try {
      s = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
    } catch (e) {
      if (take.current !== mine) return;
      go("idle");
      setError(
        e instanceof DOMException && e.name === "NotAllowedError"
          ? "마이크 권한이 거부되었습니다. 브라우저 설정에서 허용하거나 글로 발표하세요."
          : "마이크를 열지 못했습니다. 글로 발표하세요.",
      );
      return;
    }
    if (take.current !== mine) {
      s.getTracks().forEach((t) => t.stop()); // 기다리는 사이 화면을 떠났다
      return;
    }
    stream.current = s;
    const type = TYPES.find((t) => MediaRecorder.isTypeSupported(t));
    chunks.current = [];
    userStopped.current = false;
    before.current = 0;
    let rec: MediaRecorder;
    try {
      rec = new MediaRecorder(s, { ...(type ? { mimeType: type } : {}), audioBitsPerSecond: 32_000 });
      rec.ondataavailable = (e) => {
        if (e.data.size > 0) chunks.current.push(e.data);
      };
      rec.onstop = () => finalize(rec, false);
      // WebKit 은 인코더 실패를 stop 없이 error 로만 알릴 수 있다.
      rec.onerror = () => {
        if (rec.state !== "inactive") rec.stop();
        else finalize(rec, true);
      };
      recorder.current = rec;
      rec.start(1000);
    } catch {
      recorder.current = null;
      releaseMic();
      go("idle");
      setError("이 브라우저에서 녹음기를 시작하지 못했습니다. 글로 발표하세요.");
      return;
    }
    // OS 가 마이크를 가져가면 트랙이 끝난다: 녹음기도 멈추고 onstop 이 그때까지를 남긴다.
    s.getAudioTracks().forEach((t) => (t.onended = () => rec.state !== "inactive" && rec.stop()));
    since.current = performance.now();
    go("recording");
    if (document.hidden) {
      // 허락을 기다리는 사이 다른 앱으로 갔다: 바로 일시정지 (돌아와서 이어서).
      pause();
      setNotice("화면이 가려져 있어 녹음을 일시정지했습니다. 이어서 녹음하세요.");
      return;
    }
    void lockScreen();
  }

  function resume() {
    const rec = recorder.current;
    if (!rec || rec.state !== "paused") return;
    setNotice("");
    since.current = performance.now();
    rec.resume();
    go("recording");
    void lockScreen();
  }

  const overTarget = elapsed > targetMinutes * 60;
  const timing = phase === "recording" || phase === "paused" || phase === "stopping" || phase === "recorded";

  return (
    <div className="space-y-3" data-testid="present-recorder">
      {/* 단계만 읽어 준다. 시계는 live region 밖 (매초 읽지 않게). */}
      <p className="text-sm text-slate-700" aria-live="polite" data-testid="present-record-state">
        {PHASE_LABEL[phase]}
      </p>
      {timing && (
        <p className="text-sm text-slate-700">
          <span className={`tabular-nums ${overTarget ? "font-semibold text-amber-800" : ""}`} data-testid="present-elapsed">
            {clock(elapsed)}
          </span>{" "}
          / 목표 {targetMinutes}분{overTarget ? " (목표를 넘었습니다)" : ""}
        </p>
      )}
      {notice && (
        <p className="rounded-lg border border-amber-200 bg-amber-50 p-3 text-sm text-amber-900" role="status" data-testid="present-record-notice">
          {notice}
        </p>
      )}
      {error && (
        <p className="text-sm text-rose-700" role="alert" data-testid="present-record-error">
          {error}
        </p>
      )}
      {phase === "recorded" && recording && (
        // 미리듣기: 이 브라우저 안의 Blob URL 이다 (서버에 없음).
        <audio controls src={recording.url} className="w-full" data-testid="present-preview" />
      )}
      <div className="flex flex-wrap items-center gap-2">
        {(phase === "idle" || phase === "starting") && (
          <Button type="button" variant="primary" onClick={() => void start()} disabled={disabled || phase === "starting"} data-testid="present-record-start">
            녹음 시작
          </Button>
        )}
        {phase === "recording" && (
          <>
            <Button type="button" variant="primary" onClick={stop} data-testid="present-record-stop">
              녹음 끝
            </Button>
            <Button type="button" variant="outline" onClick={pause} data-testid="present-record-pause">
              일시정지
            </Button>
          </>
        )}
        {phase === "paused" && (
          <>
            <Button type="button" variant="primary" onClick={resume} data-testid="present-record-resume">
              이어서 녹음
            </Button>
            <Button type="button" variant="outline" onClick={stop} data-testid="present-record-finish">
              여기까지로 끝내기
            </Button>
          </>
        )}
        {phase === "recorded" && recording && (
          <>
            <Button type="button" variant="primary" onClick={() => onSubmit(recording)} disabled={disabled} data-testid="present-submit-audio">
              이 녹음 제출
            </Button>
            <Button type="button" variant="outline" onClick={() => void start()} disabled={disabled} data-testid="present-record-again">
              다시 녹음
            </Button>
          </>
        )}
      </div>
    </div>
  );
}
