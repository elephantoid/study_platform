import "server-only";

import { ReviewApiError, isRating, isValidCardId, reviewApiUrl } from "@/lib/review/api";
import type { FsrsRating, MockAnswerResult, MockFinish, MockSession, Readiness } from "@/lib/content/types";

/**
 * 모의면접 API 클라이언트 (server/, docs/API.md §6). 서버에서만 부른다: 브라우저는 app/interview/actions.ts 의
 * Server Action 을 거치므로 STUDY_API_TOKEN 이 클라이언트로 가지 않는다. 오류 모양은 복습 클라이언트(ReviewApiError)와 같다.
 */

const TIMEOUT_MS = 5_000;
export const DOMAIN_ID = /^[a-z]+$/;
export const MAX_COUNT = 20;


export { reviewApiUrl as mockApiUrl };

async function call<T>(base: string, path: string, init?: RequestInit): Promise<T> {
  const url = `${base.replace(/\/+$/, "")}${path}`;
  const headers: Record<string, string> = { ...(init?.headers as Record<string, string> | undefined) };
  if (init?.method === "POST") {
    headers["content-type"] = "application/json";
    const token = process.env.STUDY_API_TOKEN?.trim();
    if (token) headers.authorization = `Bearer ${token}`;
  }
  let res: Response;
  try {
    res = await fetch(url, { ...init, headers, cache: "no-store", signal: AbortSignal.timeout(TIMEOUT_MS) });
  } catch (cause) {
    throw new ReviewApiError(`mock API unreachable: ${init?.method ?? "GET"} ${path}`, undefined, undefined, { cause });
  }
  if (!res.ok) {
    const code = await res
      .json()
      .then((b: { error?: { code?: string } }) => b?.error?.code)
      .catch(() => undefined);
    throw new ReviewApiError(`mock API ${init?.method ?? "GET"} ${path} → HTTP ${res.status}`, res.status, code);
  }
  return (await res.json()) as T;
}

export function getReadiness(base: string): Promise<Readiness> {
  return call(base, "/api/mock/readiness");
}

export function createSession(base: string, domain: string, count: number): Promise<MockSession> {
  if (!DOMAIN_ID.test(domain)) throw new ReviewApiError("invalid domain", 400, "INVALID_BODY");
  return call(base, "/api/mock/sessions", { method: "POST", body: JSON.stringify({ domain, count }) });
}

export function postAnswer(
  base: string,
  sessionId: number,
  cardId: string,
  selfScore: FsrsRating,
  elapsedSec: number
): Promise<MockAnswerResult> {
  if (!Number.isSafeInteger(sessionId) || sessionId <= 0 || !isValidCardId(cardId) || !isRating(selfScore)) {
    throw new ReviewApiError("invalid answer", 400, "INVALID_BODY");
  }
  return call(base, `/api/mock/sessions/${sessionId}/answers`, {
    method: "POST",
    body: JSON.stringify({ cardId, selfScore, elapsedSec }),
  });
}

export function finishSession(base: string, sessionId: number): Promise<MockFinish> {
  if (!Number.isSafeInteger(sessionId) || sessionId <= 0) throw new ReviewApiError("invalid session", 404, "MOCK_SESSION_NOT_FOUND");
  return call(base, `/api/mock/sessions/${sessionId}/finish`, { method: "POST" });
}
