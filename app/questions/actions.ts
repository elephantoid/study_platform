"use server";

import { gradeOne, type GradeOutcome } from "@/lib/content/attempt";
import { isValidCardId } from "@/lib/review/api";

export type SubmitMcqResult = GradeOutcome;

/**
 * 4지선다 답안 제출. 정답·해설은 여기서만 돌려준다(카드 응답에는 없다, CONTRACT §3.2).
 * 클라이언트 값은 믿지 않는다: id 형식과 보기 인덱스를 다시 확인한다.
 */
export async function submitMcq(questionId: unknown, answer: unknown): Promise<SubmitMcqResult> {
  if (typeof questionId !== "string" || !isValidCardId(questionId) || typeof answer !== "number" || !Number.isInteger(answer)) {
    return { ok: false, message: "잘못된 요청입니다." };
  }
  return gradeOne(questionId, answer);
}
