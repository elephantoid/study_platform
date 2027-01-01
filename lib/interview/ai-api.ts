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

export type AiStatus = { available: boolean; model: string; digest?: string };

export type AiQuestion = { target: string; text: string; fromModel: boolean };

export type AiCreated = {
  sessionId: number;
  cardId: string;
  mockSessionId?: number;
  question: AiQuestion;
  maxFollowUps: number;
  minFollowUps: number;
};

export type AiAnswered = { sessionId: number; next: AiQuestion | null; followUpsAsked: number };

/** GET /api/ai/sessions/{id} 의 턴. 응답을 잃었을 때 화면을 서버 기록에 다시 맞춘다. */
export type AiTurn = { kind: "question" | "answer"; target?: string; text: string; fromModel?: boolean };
export type AiSessionView = { sessionId: number; cardId: string; turns: AiTurn[]; awaitingAnswer: boolean };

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

async function call<T>(base: string, path: string, timeoutMs: number, init?: RequestInit): Promise<T> {
  const url = `${base.replace(/\/+$/, "")}${path}`;
  const headers: Record<string, string> = {};
  if (init?.body !== undefined) headers["content-type"] = "application/json";
  const t = token();
  if (t) headers.authorization = `Bearer ${t}`;
  let res: Response;
  try {
    // redirect: "error" — 답·사진·토큰이 STUDY_API_URL 밖으로 따라가지 않게 (307/308 은 본문을 그대로 다시 보낸다).
    res = await fetch(url, { ...init, headers, cache: "no-store", redirect: "error", signal: AbortSignal.timeout(timeoutMs) });
  } catch (cause) {
    const timedOut = cause instanceof Error && cause.name === "TimeoutError";
    throw new ReviewApiError(`AI API unreachable: ${init?.method ?? "GET"} ${path}`, timedOut ? 504 : undefined, timedOut ? "AI_TIMEOUT" : undefined, {
      cause,
    });
  }
  if (!res.ok) {
    const code = await res
      .json()
      .then((b: { error?: { code?: string } }) => b?.error?.code)
      .catch(() => undefined);
    throw new ReviewApiError(`AI API ${init?.method ?? "GET"} ${path} → HTTP ${res.status}`, res.status, code);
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

export function createAiSession(base: string, cardId: string, mockSessionId?: number, drawing?: string): Promise<AiCreated> {
  if (!isValidCardId(cardId) || (mockSessionId !== undefined && !validSession(mockSessionId))) {
    throw new ReviewApiError("invalid AI session request", 400, "INVALID_BODY");
  }
  const body = { cardId, ...(mockSessionId === undefined ? {} : { mockSessionId }), ...(drawing === undefined ? {} : { drawing }) };
  return call(base, "/api/ai/sessions", TIMEOUT_MS.status, { method: "POST", body: JSON.stringify(body) });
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
