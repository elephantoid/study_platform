import "server-only";

import { contentApiUrl } from "./source";
import { mcqKey } from "./load";
import { gradeMcq, isMcqGradeResult } from "./grade";

const TIMEOUT_MS = 5_000;

export type GradeOutcome = { ok: true; result: import("./grade").McqGradeResult } | { ok: false; message: string };

/**
 * 4지선다 한 문항 채점. API 모드는 POST /api/attempts(토큰은 web 서버에만), 파일 모드는 content/ 정답 키로
 * lib/content/grade.ts 의 같은 규칙. 문항 화면(app/questions/actions.ts)과 모의고사(app/eip/mock/actions.ts)가 함께 쓴다.
 */
export async function gradeOne(questionId: string, answer: number): Promise<GradeOutcome> {
  const base = contentApiUrl();
  if (!base) {
    const key = mcqKey(questionId);
    const result = key && gradeMcq(questionId, key, answer);
    return result ? { ok: true, result } : { ok: false, message: "채점할 수 없는 문항이거나 보기 번호가 잘못되었습니다." };
  }
  const headers: Record<string, string> = { "content-type": "application/json" };
  const token = process.env.STUDY_API_TOKEN?.trim();
  if (token) headers.authorization = `Bearer ${token}`;
  try {
    const res = await fetch(`${base.replace(/\/+$/, "")}/api/attempts`, {
      method: "POST",
      headers,
      body: JSON.stringify({ questionId, answer }),
      cache: "no-store",
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    if (res.status === 401) return { ok: false, message: "API 토큰이 맞지 않아 채점하지 못했습니다 (STUDY_API_TOKEN)." };
    if (!res.ok) return { ok: false, message: "채점하지 못했습니다. 잠시 후 다시 시도하세요." };
    const r: unknown = await res.json();
    if (!isMcqGradeResult(r) || r.questionId !== questionId) return { ok: false, message: "채점 응답 형식이 올바르지 않습니다." };
    return { ok: true, result: r };
  } catch (e) {
    console.error(e);
    return { ok: false, message: "채점 서버에 연결하지 못했습니다." };
  }
}
