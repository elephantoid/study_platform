import "server-only";

import { contentApiUrl } from "@/lib/content/source";
import type { FsrsRating, ReviewQueueResponse, ReviewResult, ReviewStats } from "@/lib/content/types";

/**
 * 복습(FSRS) API 클라이언트 (server/, docs/API.md §4). 서버에서만 부른다.
 * 브라우저는 Rust 서버를 직접 부르지 않는다: 평가는 app/review/actions.ts 의 Server Action 이 여기를 거친다.
 * 그래서 STUDY_API_TOKEN 은 web 서버 프로세스에만 있고 클라이언트 번들·응답에 실리지 않는다.
 *
 * STUDY_API_URL 이 없으면(파일 모드) 복습 저장소가 없다. reviewApiUrl() 이 undefined 를 돌려주고
 * 화면은 저장하지 않는 데모로 동작한다.
 */

const TIMEOUT_MS = 5_000;
const CARD_ID = /^[a-z0-9]+(-[a-z0-9]+)*$/;

export class ReviewApiError extends Error {
  constructor(
    message: string,
    readonly status?: number,
    readonly code?: string,
    options?: { cause?: unknown }
  ) {
    super(message, options);
    this.name = "ReviewApiError";
  }
}

export function reviewApiUrl(): string | undefined {
  return contentApiUrl();
}

export function isValidCardId(id: string): boolean {
  return id.length <= 80 && CARD_ID.test(id);
}

export function isRating(n: unknown): n is FsrsRating {
  return n === 1 || n === 2 || n === 3 || n === 4;
}

async function call<T>(base: string, path: string, init?: RequestInit): Promise<T> {
  const url = `${base.replace(/\/+$/, "")}${path}`;
  let res: Response;
  try {
    res = await fetch(url, { ...init, cache: "no-store", signal: AbortSignal.timeout(TIMEOUT_MS) });
  } catch (cause) {
    throw new ReviewApiError(`review API unreachable: ${init?.method ?? "GET"} ${path}`, undefined, undefined, { cause });
  }
  if (!res.ok) {
    const code = await res
      .json()
      .then((b: { error?: { code?: string } }) => b?.error?.code)
      .catch(() => undefined);
    throw new ReviewApiError(`review API ${init?.method ?? "GET"} ${path} → HTTP ${res.status}`, res.status, code);
  }
  return (await res.json()) as T;
}

export function getQueue(base: string, limit = 20): Promise<ReviewQueueResponse> {
  return call(base, `/api/review/queue?limit=${Math.max(1, Math.min(200, Math.floor(limit)))}`);
}

export function getStats(base: string): Promise<ReviewStats> {
  return call(base, "/api/review/stats");
}

export function postRating(base: string, questionId: string, rating: FsrsRating): Promise<ReviewResult> {
  if (!isValidCardId(questionId)) throw new ReviewApiError("invalid card id", 400, "INVALID_ID");
  const headers: Record<string, string> = { "content-type": "application/json" };
  const token = process.env.STUDY_API_TOKEN?.trim();
  if (token) headers.authorization = `Bearer ${token}`;
  return call(base, `/api/review/${questionId}`, {
    method: "POST",
    headers,
    body: JSON.stringify({ rating }),
  });
}
