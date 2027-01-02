import "server-only";

import { ReviewApiError, isValidCardId } from "@/lib/review/api";

/**
 * AI 면접관 API 클라이언트 (server/, docs/API.md §8·§8.3). 서버에서만 부른다: 브라우저는
 * app/interview/ai/actions.ts 의 Server Action 을 거친다. AI 라우트는 읽기까지 모두 Bearer 토큰이 필요하다.
 * 모델은 이 Mac 의 Ollama 이고, web 은 모델 서버 주소를 모른다 (tests/unit/no-paid-ai.test.ts).
 */

/** 서버 쪽 상한(대기 + 호출: 턴 60 s, 채점 180 s)보다 조금 길게. */
const TIMEOUT_MS = { status: 5_000, turn: 130_000, grade: 370_000 } as const;
export const MAX_ANSWER_BYTES = 8 * 1024;
/** 그림 판독 글 상한 (서버 MAX_DRAWING_CHARS). */
export const MAX_DRAWING_CHARS = 4000;
/**
 * 그림 base64 상한. Server Action 본문 기본 상한(1 MB)을 넘지 않게 브라우저가 줄여 보낸다
 * (next.config.ts 의 bodySizeLimit 을 올리지 않는다).
 */
export const MAX_IMAGE_BASE64 = 900_000;

/** judge: 손코딩 판정기(STUDY_JUDGE_SOCKET)가 켜져 있다 (B2). stt: 발표 녹음 전사(whisper-server 비밀 경로)가 설정됐다 (C1). */
export type AiStatus = { available: boolean; model: string; digest?: string; judge?: boolean; stt?: boolean };

/** 숨은 테스트 결과 (judge/judge.py). 정답 판정은 이것만 한다 — 모델이 아니다. */
export type JudgeResult = {
  passed: number;
  total: number;
  timedOut: boolean;
  elapsedMs?: number;
  compileError?: string;
  firstFailure?: { index: number; input: string; expected: string; actual?: string; error?: string };
};
/** 코드 상한 (서버 judge::MAX_CODE_BYTES). */
export const MAX_CODE_BYTES = 8192;
/** 판정 호출: 판정기 벽시계 10 s + 기동. 서버 상한 20 s 보다 조금 길게. */
const JUDGE_TIMEOUT_MS = 25_000;

export type AiQuestion = { target: string; text: string; fromModel: boolean };

export type AiCreated = {
  sessionId: number;
  cardId: string;
  mockSessionId?: number;
  question: AiQuestion;
  maxFollowUps: number;
  minFollowUps: number;
  /** 손코딩: 서버가 제출 코드로 돌린 숨은 테스트 결과. */
  judge?: JudgeResult;
};

export type AiAnswered = { sessionId: number; next: AiQuestion | null; followUpsAsked: number };

/** GET /api/ai/sessions/{id} 의 턴. 응답을 잃었을 때 화면을 서버 기록에 다시 맞춘다. */
export type AiTurn = { kind: "question" | "answer"; target?: string; text: string; fromModel?: boolean };
export type AiSessionView = {
  sessionId: number;
  cardId: string;
  turns: AiTurn[];
  awaitingAnswer: boolean;
  drawing?: string;
  coding?: { problem: string; code: string; judge: JudgeResult };
};

export type AiBasis = { field: string; quote: string };
export type AiAxis = { score: number; answerQuote: string; basis?: AiBasis };

export type AiScore = {
  sessionId: number;
  cached: boolean;
  total: number;
  verdict: "pass" | "partial" | "fail";
  readinessScore: 1 | 2 | 3 | 4;
  criteria: { id: string; desc: string; awarded: number; points: number; evidence: string }[];
  deductions: { desc: string; points: number }[];
  mustHaveMissing: string[];
  uncited: string[];
  axes: { accuracy: AiAxis | null; depth: AiAxis | null; tradeoff: AiAxis | null; delivery: AiAxis | null };
  feedbackKo: string;
  outsideCardNote: string;
};

function token(): string | undefined {
  return process.env.STUDY_API_TOKEN?.trim() || undefined;
}

async function call<T>(base: string, path: string, timeoutMs: number, init?: RequestInit, contentType = "application/json"): Promise<T> {
  const url = `${base.replace(/\/+$/, "")}${path}`;
  // 오류 메시지(서버 로그로 간다)에는 질의를 싣지 않는다: 발표 자유 주제가 들어 있다.
  const where = path.split("?")[0];
  const headers: Record<string, string> = {};
  if (init?.body !== undefined) headers["content-type"] = contentType;
  const t = token();
  if (t) headers.authorization = `Bearer ${t}`;
  let res: Response;
  try {
    // redirect: "error" — 답·사진·토큰이 STUDY_API_URL 밖으로 따라가지 않게 (307/308 은 본문을 그대로 다시 보낸다).
    res = await fetch(url, { ...init, headers, cache: "no-store", redirect: "error", signal: AbortSignal.timeout(timeoutMs) });
  } catch (cause) {
    const timedOut = cause instanceof Error && cause.name === "TimeoutError";
    throw new ReviewApiError(`AI API unreachable: ${init?.method ?? "GET"} ${where}`, timedOut ? 504 : undefined, timedOut ? "AI_TIMEOUT" : undefined, {
      cause,
    });
  }
  if (!res.ok) {
    const code = await res
      .json()
      .then((b: { error?: { code?: string } }) => b?.error?.code)
      .catch(() => undefined);
    throw new ReviewApiError(`AI API ${init?.method ?? "GET"} ${where} → HTTP ${res.status}`, res.status, code);
  }
  return (await res.json()) as T;
}

function validSession(id: number): boolean {
  return Number.isSafeInteger(id) && id > 0;
}

/** 토큰이 없으면 AI 라우트가 없다(404): 화면은 "쓸 수 없음" 으로 처리한다. */
export async function getAiStatus(base: string): Promise<AiStatus> {
  if (!token()) return { available: false, model: "" };
  return call(base, "/api/ai/status", TIMEOUT_MS.status);
}

/** 세션 곁에 두는 것: 그림 판독(B1) 또는 코드(B2) 중 하나. 코드면 서버가 숨은 테스트를 직접 돌린다. */
export type AiSessionExtra = { drawing: string } | { coding: { problem: string; code: string } };

export function createAiSession(base: string, cardId: string, mockSessionId?: number, extra?: AiSessionExtra): Promise<AiCreated> {
  if (!isValidCardId(cardId) || (mockSessionId !== undefined && !validSession(mockSessionId))) {
    throw new ReviewApiError("invalid AI session request", 400, "INVALID_BODY");
  }
  const body = { cardId, ...(mockSessionId === undefined ? {} : { mockSessionId }), ...extra };
  // 코드가 있으면 판정까지 기다린다.
  const timeout = extra && "coding" in extra ? JUDGE_TIMEOUT_MS : TIMEOUT_MS.status;
  return call(base, "/api/ai/sessions", timeout, { method: "POST", body: JSON.stringify(body) });
}

/** 세션 없이 숨은 테스트만 돌린다 (B2). 코드는 서버가 로그에 남기지 않는다. */
export function runJudge(base: string, cardId: string, problem: string, code: string): Promise<JudgeResult> {
  if (!isValidCardId(cardId)) throw new ReviewApiError("invalid card", 400, "INVALID_ID");
  return call(base, "/api/ai/judge", JUDGE_TIMEOUT_MS, { method: "POST", body: JSON.stringify({ cardId, problem, code }) });
}

/** expectedTurns: 화면에 있는 턴 수. 서버 기록과 다르면 409 AI_SESSION_CHANGED (못 본 질문에 답이 붙지 않는다). */
export function postAiAnswer(base: string, sessionId: number, text: string, expectedTurns: number): Promise<AiAnswered> {
  if (!validSession(sessionId)) throw new ReviewApiError("invalid session", 404, "AI_SESSION_NOT_FOUND");
  return call(base, `/api/ai/sessions/${sessionId}/answers`, TIMEOUT_MS.turn, {
    method: "POST",
    body: JSON.stringify({ text, expectedTurns }),
  });
}

export function getAiSession(base: string, sessionId: number): Promise<AiSessionView> {
  if (!validSession(sessionId)) throw new ReviewApiError("invalid session", 404, "AI_SESSION_NOT_FOUND");
  return call(base, `/api/ai/sessions/${sessionId}`, TIMEOUT_MS.status);
}

/** 화이트보드 판독 (B1). 이미지는 서버가 저장하지 않는다 (결정 5). */
export function readDrawing(base: string, cardId: string, image: string): Promise<{ cardId: string; drawingSummary: string }> {
  if (!isValidCardId(cardId)) throw new ReviewApiError("invalid card", 400, "INVALID_ID");
  return call(base, "/api/ai/read", TIMEOUT_MS.grade, { method: "POST", body: JSON.stringify({ cardId, image }) });
}

export function gradeAiSession(base: string, sessionId: number): Promise<AiScore> {
  if (!validSession(sessionId)) throw new ReviewApiError("invalid session", 404, "AI_SESSION_NOT_FOUND");
  return call(base, `/api/ai/sessions/${sessionId}/grade`, TIMEOUT_MS.grade, { method: "POST" });
}

// ---------- 발표 연습 (C1, docs/API.md §8.4) ----------

/** 서버 상한: 녹음 12 MiB·10분 30초, 글 12 000자, 주제 200자(한 줄). */
export const MAX_AUDIO_BYTES = 12 * 1024 * 1024;
export const MAX_TALK_CHARS = 12_000;
export const MAX_TOPIC_CHARS = 200;
export const TARGET_MINUTES = [3, 5, 10] as const;
export type TargetMinutes = (typeof TARGET_MINUTES)[number];
/** 서버가 머리 바이트로 확인하는 형식. 코덱 매개변수(`;codecs=opus`)는 떼고 보낸다. */
export const AUDIO_TYPES = ["audio/webm", "audio/mp4", "audio/ogg", "audio/wav"] as const;
export type AudioType = (typeof AUDIO_TYPES)[number];
/** 전사(10분 ≈ 20 s)지만 서버는 GPU 대기 180 s + 호출 180 s 까지 기다린다: 채점과 같은 상한. */
const STT_TIMEOUT_MS = TIMEOUT_MS.grade;

export type TalkSubject = { cardId: string } | { topic: string };

export type TalkTiming = {
  source: "audio" | "text";
  targetMinutes: TargetMinutes;
  seconds: number;
  speechSeconds?: number;
  syllables: number;
  syllablesPerMinute: number;
  longPauses: { at: number; seconds: number }[];
  pace: "short" | "onTime" | "long";
  rate?: "slow" | "normal" | "fast";
};

export type TalkView = {
  presentationId: number;
  cardId?: string;
  topic?: string;
  source: "audio" | "text";
  transcript: string;
  segments?: { start: number; end: number; text: string }[];
  timing: TalkTiming;
  model: string;
  createdAt: string;
};

export type TalkAxis = { score: number | null; talkQuote?: string };
export type TalkQuestion = { kind: "followUp" | "weakSpot"; text: string; followUpId?: string; talkQuote?: string };
export type TalkEvaluation = {
  presentationId: number;
  cached: boolean;
  axes: { structure: TalkAxis; clarity: TalkAxis; preparedness: TalkAxis };
  feedbackKo: string;
  questions: TalkQuestion[];
  uncited: string[];
  timing: TalkTiming;
};

function subjectQuery(subject: TalkSubject): Record<string, string> {
  return "cardId" in subject ? { cardId: subject.cardId } : { topic: subject.topic };
}

/** 글 발표. 시간은 서버가 음절 ÷ 350/분으로 추정한다. */
export function createTextTalk(base: string, subject: TalkSubject, targetMinutes: TargetMinutes, text: string): Promise<TalkView> {
  return call(base, "/api/ai/presentations", TIMEOUT_MS.status, {
    method: "POST",
    body: JSON.stringify({ ...subjectQuery(subject), targetMinutes, text }),
  });
}

/** 녹음 발표. 녹음은 서버가 whisper-server 로 넘기기만 하고 저장·로그하지 않는다 (결정 5). */
export function createAudioTalk(base: string, subject: TalkSubject, targetMinutes: TargetMinutes, audio: ArrayBuffer, type: AudioType): Promise<TalkView> {
  const qs = new URLSearchParams({ ...subjectQuery(subject), targetMinutes: String(targetMinutes) });
  return call(base, `/api/ai/presentations/audio?${qs}`, STT_TIMEOUT_MS, { method: "POST", body: audio }, type);
}

/** 한 번만 모델을 부른다. 이후 호출은 저장된 평가 (cached). */
export function evaluateTalk(base: string, id: number): Promise<TalkEvaluation> {
  if (!validSession(id)) throw new ReviewApiError("invalid presentation", 404, "AI_PRESENTATION_NOT_FOUND");
  return call(base, `/api/ai/presentations/${id}/evaluate`, TIMEOUT_MS.grade, { method: "POST" });
}
