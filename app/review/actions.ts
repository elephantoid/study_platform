"use server";

import { isRating, isValidCardId, postRating, ReviewApiError, reviewApiUrl } from "@/lib/review/api";
import type { ReviewResult } from "@/lib/content/types";

export type SubmitReviewResult = { ok: true; result: ReviewResult } | { ok: false; message: string };

/**
 * 복습 평가 제출 (POST /api/review/{id}). Server Action 이라 토큰이 브라우저로 가지 않고,
 * Next 가 Origin 을 검사해 다른 사이트에서 보낸 요청을 막는다.
 * 클라이언트 값은 믿지 않는다: id 형식과 평점 1–4 를 여기서 다시 확인한다.
 */
export async function submitReview(questionId: unknown, rating: unknown): Promise<SubmitReviewResult> {
  const base = reviewApiUrl();
  if (!base) return { ok: false, message: "복습 저장소(API)가 연결되지 않았습니다." };
  if (typeof questionId !== "string" || !isValidCardId(questionId) || !isRating(rating)) {
    return { ok: false, message: "잘못된 요청입니다." };
  }
  try {
    return { ok: true, result: await postRating(base, questionId, rating) };
  } catch (e) {
    console.error(e);
    if (e instanceof ReviewApiError && e.status === 401) {
      return { ok: false, message: "API 토큰이 맞지 않아 저장하지 못했습니다 (STUDY_API_TOKEN)." };
    }
    return { ok: false, message: "평가를 저장하지 못했습니다. 잠시 후 다시 시도하세요." };
  }
}
