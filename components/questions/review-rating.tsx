"use client";

import * as React from "react";
import type { FsrsRating, ReviewResult } from "@/lib/content/types";
import { submitReview } from "@/app/review/actions";
import { SelfRating } from "./self-rating";

/**
 * 문항 화면의 FSRS 평가. API 모드(reviewLive)면 고르는 즉시 복습 저장소에 저장하고 서버가 정한 다음 간격을 보인다.
 * 파일 모드는 저장소가 없으므로 고른 값만 보이고, SelfRating 이 "저장되지 않습니다" 라고 밝힌다.
 * 한 번 고르면 바꾸지 않는다: 같은 카드를 두 번 평가하면 FSRS 상태가 두 번 움직인다.
 */
export function ReviewRating({
  cardId,
  reviewLive,
  allowed,
  note,
}: {
  cardId: string;
  reviewLive: boolean;
  allowed?: FsrsRating[];
  note?: React.ReactNode;
}) {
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
      const res = await submitReview(cardId, r);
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
        allowed={allowed}
        note={note}
        recordedMessage={
          saved ? <> 로 저장했습니다. {saved.scheduledDays > 0 ? `${saved.scheduledDays}일 뒤` : "오늘 안에"} 복습 큐에 다시 나옵니다.</> : undefined
        }
      />
      {error && (
        <p role="alert" className="text-xs font-semibold text-rose-700">
          {error}
        </p>
      )}
    </div>
  );
}
