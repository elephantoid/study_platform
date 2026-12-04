"use server";

import { gradeOne } from "@/lib/content/attempt";
import { getCard } from "@/lib/content/source";
import type { McqGradeResult } from "@/lib/content/grade";
import { isValidCardId } from "@/lib/review/api";

export type MockAnswer = { id: string; choice: number | null };
export type MockGradeItem = { id: string; choice: number | null; result: McqGradeResult | null };
export type GradeMockResult = { ok: true; items: MockGradeItem[] } | { ok: false; message: string };

const MAX_QUESTIONS = 100;

/**
 * 모의고사 일괄 채점. 시험지를 제출한 뒤이므로 모든 문항의 정답·해설을 돌려준다.
 * 답하지 않은 문항(choice null)은 정답 키를 얻으려고 보기 0 으로 채점하되 결과는 오답으로 바꾼다.
 * eip 4지선다만 받는다. 클라이언트 값은 다시 검증한다.
 */
export async function gradeMock(answers: unknown): Promise<GradeMockResult> {
  if (!Array.isArray(answers) || answers.length === 0 || answers.length > MAX_QUESTIONS) return { ok: false, message: "잘못된 요청입니다." };
  const clean: MockAnswer[] = [];
  for (const a of answers as MockAnswer[]) {
    if (!a || typeof a.id !== "string" || !isValidCardId(a.id)) return { ok: false, message: "잘못된 요청입니다." };
    if (a.choice !== null && (typeof a.choice !== "number" || !Number.isInteger(a.choice))) return { ok: false, message: "잘못된 요청입니다." };
    clean.push({ id: a.id, choice: a.choice });
  }
  const items = await Promise.all(
    clean.map(async (a): Promise<MockGradeItem> => {
      const card = await getCard(a.id);
      if (!card || card.type !== "mcq" || !card.roles.includes("eip")) return { id: a.id, choice: a.choice, result: null };
      const g = await gradeOne(a.id, a.choice ?? 0);
      if (!g.ok) return { id: a.id, choice: a.choice, result: null };
      const result = a.choice === null ? { ...g.result, correct: false, score: 0 as const, verdict: "fail" as const, suggestedRating: 1 as const } : g.result;
      return { id: a.id, choice: a.choice, result };
    })
  );
  if (items.some((i) => i.result === null)) return { ok: false, message: "일부 문항을 채점하지 못했습니다. 잠시 후 다시 시도하세요." };
  return { ok: true, items };
}
