"use client";

import * as React from "react";
import type { CardView } from "@/lib/content/types";
import type { McqGradeResult } from "@/lib/content/grade";
import { McqSolve } from "./mcq-solve";
import { ReviewRating } from "./review-rating";

/**
 * 문항 화면의 4지선다 카드. 채점(서버 액션)은 로그인 없이 된다: 결정적 채점이라 GRADER 의 모델 채점과 달리
 * 지어낼 점수가 없다(CONTRACT §3.2). 평가는 복습 API 가 연결되어 있으면 저장한다(API 모드).
 * 오답이면 평점을 Again(1)으로 고정한다: 틀린 문항을 Good 으로 매기면 FSRS 안정도가 거짓이 된다.
 */
export function McqCardBody({ card, reviewLive }: { card: CardView; reviewLive: boolean }) {
  return <McqSolve card={card} after={(r) => <McqRating key={r.questionId} card={card} result={r} reviewLive={reviewLive} />} />;
}

export function McqRating({ card, result, reviewLive }: { card: CardView; result: McqGradeResult; reviewLive: boolean }) {
  return (
    <ReviewRating
      cardId={card.id}
      reviewLive={reviewLive}
      allowed={result.correct ? undefined : [1]}
      note={result.correct ? "정답이면 기본은 3 · Good 입니다. 헷갈렸으면 2, 아주 쉬웠으면 4 를 고르세요." : "오답이라 평점은 1 · Again 으로 고정됩니다."}
    />
  );
}
