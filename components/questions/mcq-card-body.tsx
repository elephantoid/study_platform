"use client";

import * as React from "react";
import type { CardView, FsrsRating, ReviewResult } from "@/lib/content/types";
import type { McqGradeResult } from "@/lib/content/grade";
import { submitReview } from "@/app/review/actions";
import { McqSolve } from "./mcq-solve";
import { SelfRating } from "./self-rating";

/**
 * 문항 화면의 4지선다 카드. 채점(서버 액션)은 로그인 없이 된다: 결정적 채점이라 GRADER 의 모델 채점과 달리
 * 지어낼 점수가 없다(CONTRACT §3.2). 평가는 복습 API 가 연결되어 있으면 저장한다(API 모드).
 * 오답이면 평점을 Again(1)으로 고정한다: 틀린 문항을 Good 으로 매기면 FSRS 안정도가 거짓이 된다.
 */
export function McqCardBody({ card, reviewLive }: { card: CardView; reviewLive: boolean }) {
  return <McqSolve card={card} after={(r) => <McqRating key={r.questionId} card={card} result={r} reviewLive={reviewLive} />} />;
}

export function McqRating({ card, result, reviewLive }: { card: CardView; result: McqGradeResult; reviewLive: boolean }) {
  const [rating, setRating] = React.useState<FsrsRating | null>(null);
  const [saved, setSaved] = React.useState<ReviewResult | null>(null);
  const [pending, setPending] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  const rate = async (r: FsrsRating) => {
    if (pending || saved || rating !== null) return;
    if (!reviewLive) return setRating(r);
    setPending(true);
    setError(null);
    try {
      const res = await submitReview(card.id, r);
      if (res.ok) {
        setRating(r);
        setSaved(res.result);
      } else setError(res.message);
    } catch {
      setError("평가를 저장하지 못했습니다.");
    } finally {
      setPending(false);
    }
  };

  return (
    <div className="space-y-2">
      <SelfRating
        value={rating}
        onRate={(r) => void rate(r)}
        disabled={pending || Boolean(saved) || rating !== null}
        allowed={result.correct ? undefined : [1]}
        note={result.correct ? "정답이면 기본은 3 · Good 입니다. 헷갈렸으면 2, 아주 쉬웠으면 4 를 고르세요." : "오답이라 평점은 1 · Again 으로 고정됩니다."}
        recordedMessage={saved ? <> 로 저장했습니다. {saved.scheduledDays > 0 ? `${saved.scheduledDays}일 뒤` : "오늘 안에"} 다시 나옵니다.</> : undefined}
      />
      {error && (
        <p role="alert" className="text-xs font-semibold text-rose-700">
          {error}
        </p>
      )}
    </div>
  );
}
