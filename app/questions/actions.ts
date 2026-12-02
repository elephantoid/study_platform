"use server";

import { contentApiUrl } from "@/lib/content/source";
import { mcqKey } from "@/lib/content/load";
import { gradeMcq, isMcqGradeResult, type McqGradeResult } from "@/lib/content/grade";
import { isValidCardId } from "@/lib/review/api";

export type SubmitMcqResult =
  { ok: true; result: McqGradeResult } | { ok: false; message: string };

const TIMEOUT_MS = 5_000;

/**
 * 4지선다 답안 제출. 정답·해설은 여기서만 돌려준다(카드 응답에는 없다, CONTRACT §3.2).
 * API 모드: POST /api/attempts (토큰은 web 서버에만 있다). 파일 모드: content/ 의 정답 키로 같은 규칙으로 채점한다.
 * 클라이언트 값은 믿지 않는다: id 형식과 보기 인덱스를 다시 확인한다.
 */
export async function submitMcq(
  questionId: unknown,
  answer: unknown,
): Promise<SubmitMcqResult> {
  if (
    typeof questionId !== "string" ||
    !isValidCardId(questionId) ||
    typeof answer !== "number" ||
    !Number.isInteger(answer)
  ) {
    return { ok: false, message: "잘못된 요청입니다." };
  }
  const base = contentApiUrl();
  if (!base) {
    const key = mcqKey(questionId);
    const result = key && gradeMcq(questionId, key, answer);
    return result
      ? { ok: true, result }
      : {
          ok: false,
          message: "채점할 수 없는 문항이거나 보기 번호가 잘못되었습니다.",
        };
  }
  const headers: Record<string, string> = {
    "content-type": "application/json",
  };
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
    if (res.status === 401)
      return {
        ok: false,
        message: "API 토큰이 맞지 않아 채점하지 못했습니다 (STUDY_API_TOKEN).",
      };
    if (!res.ok)
      return {
        ok: false,
        message: "채점하지 못했습니다. 잠시 후 다시 시도하세요.",
      };
    const r: unknown = await res.json();
    if (!isMcqGradeResult(r) || r.questionId !== questionId) return { ok: false, message: "채점 응답 형식이 올바르지 않습니다." };
    return { ok: true, result: r };
  } catch (e) {
    console.error(e);
    return { ok: false, message: "채점 서버에 연결하지 못했습니다." };
  }
}
