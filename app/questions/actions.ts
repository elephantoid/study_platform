"use server";

import { gradeOne, type GradeOutcome } from "@/lib/content/attempt";
import { openRubric } from "@/lib/content/load";
import type { OpenRubric } from "@/lib/content/self-grade";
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

export type RevealRubricResult = { ok: true; rubric: OpenRubric } | { ok: false; message: string };

/**
 * 서술형 rubric 공개 (자가 채점용). 카드 응답에는 rubric 을 싣지 않으므로(API.md §2) 답안 제출 뒤 화면이 여기로 받는다.
 * 모델 채점(GRADER.md)이 생기면 채점 응답의 criteria 로 대체한다.
 */
export async function revealRubric(questionId: unknown): Promise<RevealRubricResult> {
  if (typeof questionId !== "string" || !isValidCardId(questionId)) return { ok: false, message: "잘못된 요청입니다." };
  const rubric = openRubric(questionId);
  return rubric ? { ok: true, rubric } : { ok: false, message: "이 문항에는 채점 기준이 없습니다." };
}
