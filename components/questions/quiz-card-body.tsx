"use client";

import * as React from "react";
import Link from "next/link";
import type { CardView, FsrsRating } from "@/lib/content/types";
import { formatTimestamp } from "@/lib/format";
import { Markdown } from "@/components/common/markdown";
import { AuthGateBanner } from "@/components/common/auth-gate-banner";
import { useDemoSession } from "@/components/layout/demo-session";
import { Button, buttonVariants } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { FollowUpSelfCheck } from "./follow-up-self-check";
import { SelfRating } from "./self-rating";

const MAX_ANSWER = 3000; // API.md §4 POST /api/attempts: 답안 1~3000자

/**
 * 서술형 퀴즈 카드(type: open). 답을 낸 뒤에만 결과 영역과 꼬리질문을 연다. 4지선다는 McqCardBody 가 맡는다.
 * 서술형 채점(모델)은 아직 없다(API.md §5). 클라이언트에서 점수를 지어내지 않는다.
 * - draft 문항: GRADER R2 대로 AI 채점 대신 모범답안만 보여 준다.
 */
export function QuizCardBody({ card }: { card: CardView }) {
  const { isLoggedIn } = useDemoSession();
  const [answer, setAnswer] = React.useState("");
  const [submitted, setSubmitted] = React.useState(false);
  const [rating, setRating] = React.useState<FsrsRating | null>(null);
  const canSubmit = answer.trim().length > 0;

  if (!isLoggedIn) return <AuthGateBanner actionLabel="답안 제출과 꼬리질문 답변" />;

  return (
    <>
      <div className="space-y-3" data-testid="quiz-card-body">
        <label htmlFor="main-open-answer" className="block text-xs font-semibold text-slate-700">
          나의 답변
        </label>
        <Textarea
          id="main-open-answer"
          value={answer}
          maxLength={MAX_ANSWER}
          disabled={submitted}
          onChange={(e) => setAnswer(e.target.value)}
          placeholder="핵심 원리, 장단점, 실패 모드를 구조화해 작성하세요"
          rows={5}
        />
        <p className="text-right text-[11px] text-slate-500">
          {answer.length} / {MAX_ANSWER}
        </p>

        {!submitted && (
          <div className="flex justify-end">
            <Button type="button" variant="primary" size="sm" disabled={!canSubmit} onClick={() => setSubmitted(true)} data-testid="submit-main-answer-btn">
              답안 제출
            </Button>
          </div>
        )}

        {submitted && (
          <div data-testid="answer-result-panel" className="space-y-4 rounded-xl border border-indigo-200 bg-indigo-50/40 p-4">
            <p data-testid="grading-pending" className="text-xs font-semibold text-indigo-950">
              {card.status === "draft"
                ? "검수 전(draft) 문항이라 AI 채점 대신 모범답안을 보여 줍니다 (GRADER R2). 점수는 매기지 않습니다."
                : "채점 준비 중입니다. 채점 API 가 연결되면 항목별 점수와 근거가 여기에 표시됩니다."}
            </p>
            {card.modelAnswerKo && (
              <div data-testid="model-answer" className="rounded-lg border border-slate-200 bg-white p-3">
                <p className="mb-1 text-xs font-bold text-slate-800">모범답안</p>
                <Markdown>{card.modelAnswerKo}</Markdown>
              </div>
            )}
            <SelfRating value={rating} onRate={setRating} />
            {card.reviewTarget.segment && (
              <div className="flex flex-col justify-between gap-2 rounded-lg border border-indigo-200 bg-white p-3 text-xs sm:flex-row sm:items-center">
                <span>
                  🎯 복습할 강의 구간: {card.reviewTarget.segment.lectureId} · {formatTimestamp(card.reviewTarget.segment.startSec)}
                </span>
                <Link
                  href={`/lectures/${card.reviewTarget.segment.lectureId}?t=${card.reviewTarget.segment.startSec}`}
                  className={buttonVariants({ variant: "outline", size: "sm" })}
                >
                  강의 구간으로 이동 →
                </Link>
              </div>
            )}
          </div>
        )}
      </div>
      {submitted && card.followUps && <FollowUpSelfCheck followUps={card.followUps} canAnswer />}
    </>
  );
}
