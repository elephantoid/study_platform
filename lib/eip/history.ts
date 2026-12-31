/**
 * 시험 트랙 풀이 이력과 모의고사 결과의 브라우저 로컬 기록(이 기기·이 브라우저만).
 * lib/eip/progress.ts 의 "문항마다 마지막 결과" 기록과 달리 시도를 모두(문항당 최근 MAX_ATTEMPTS 회) 남긴다.
 * 약점 학습(오답노트·세부항목 정답률·간격 반복)과 합격 준비도가 읽는다. 저장소가 막혀 있으면 조용히 건너뛴다.
 */

import type { Attempt, History } from "@/lib/eip/weak";
import type { MockResult } from "@/lib/eip/readiness";

const ATTEMPTS_KEY = "study.mcq.history.v1";
const MOCKS_KEY = "study.eip.mocks.v1";
const EVENT = "eip-history";
export const MAX_ATTEMPTS = 20;
export const MAX_MOCKS = 50;

function read(key: string): string {
  try {
    return window.localStorage.getItem(key) ?? "";
  } catch {
    return "";
  }
}

function write(key: string, value: unknown): void {
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
    window.dispatchEvent(new Event(EVENT));
  } catch {
    /* 사생활 보호 모드 등: 기록 없이 계속한다 */
  }
}

function parse<T>(raw: string, ok: (v: unknown) => v is T, fallback: T): T {
  try {
    const v = raw ? (JSON.parse(raw) as unknown) : fallback;
    return ok(v) ? v : fallback;
  } catch {
    return fallback;
  }
}

const isObject = (v: unknown): v is Record<string, unknown> => Boolean(v) && typeof v === "object" && !Array.isArray(v);
const isAttempt = (v: unknown): v is Attempt => isObject(v) && typeof v.correct === "boolean" && typeof v.at === "string";

/** useSyncExternalStore 스냅샷: 원문 문자열(값이 같으면 같은 문자열). */
export const rawHistory = () => read(ATTEMPTS_KEY);
export const rawMocks = () => read(MOCKS_KEY);

export function parseHistory(raw: string): History {
  const v = parse(raw, isObject, {});
  const out: History = {};
  for (const [id, list] of Object.entries(v)) if (Array.isArray(list)) out[id] = list.filter(isAttempt);
  return out;
}

export function parseMocks(raw: string): MockResult[] {
  return parse(raw, Array.isArray, [] as unknown[]).filter(
    (r): r is MockResult => isObject(r) && typeof r.at === "string" && typeof r.average === "number" && Array.isArray(r.subjects)
  );
}

export function subscribeHistory(onChange: () => void): () => void {
  window.addEventListener("storage", onChange);
  window.addEventListener(EVENT, onChange);
  return () => {
    window.removeEventListener("storage", onChange);
    window.removeEventListener(EVENT, onChange);
  };
}

export function appendAttempt(cardId: string, correct: boolean, at: string = new Date().toISOString()): void {
  const all = parseHistory(rawHistory());
  all[cardId] = [...(all[cardId] ?? []), { correct, at }].slice(-MAX_ATTEMPTS);
  write(ATTEMPTS_KEY, all);
}

export function appendMock(result: MockResult): void {
  write(MOCKS_KEY, [...parseMocks(rawMocks()), result].slice(-MAX_MOCKS));
}
