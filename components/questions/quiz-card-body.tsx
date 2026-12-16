"use client";

import * as React from "react";
import type { CardView } from "@/lib/content/types";
import { formatTimestamp } from "@/lib/format";
import { Markdown } from "@/components/common/markdown";
import { Button, buttonVariants } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { FollowUpSelfCheck } from "./follow-up-self-check";
import { ReviewRating } from "./review-rating";
import { RubricSelfGrade } from "./rubric-self-grade";

const SUGGESTED = { 1: "1 · Again", 2: "2 · Hard", 3: "3 · Good" } as const;

const MAX_ANSWER = 3000; // API.md §4 POST /api/attempts: 답안 1~3000자

/**
 * 서술형 퀴즈 카드(type: open). 답을 낸 뒤에만 결과 영역과 꼬리질문을 연다. 4지선다는 McqCardBody 가 맡는다.
 * 서술형 채점(모델)은 아직 없다(API.md §5). 클라이언트에서 점수를 지어내지 않는다.
 * - draft 문항: GRADER R2 대로 AI 채점 대신 모범답안만 보여 준다.
 * - 로그인 없이 답한다(단일 사용자 앱, CONTRACT §5). 답안은 서버로 보내지 않고 이 화면에서 모범답안과 비교만 한다.
 * - 자가 평가는 API 모드(reviewLive)면 복습 큐에 저장된다.
 */
export function QuizCardBody({ card, reviewLive }: { card: CardView; reviewLive: boolean }) {
  const [answer, setAnswer] = React.useState("");
  const [submitted, setSubmitted] = React.useState(false);
  const canSubmit = answer.trim().length > 0;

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
            <RubricSelfGrade
              cardId={card.id}
              after={(g) => (
                <ReviewRating
                  cardId={card.id}
                  reviewLive={reviewLive}
                  note={
                    g
                      ? `자가 채점 결과로는 ${SUGGESTED[g.suggestedRating]} 을 권합니다. Easy 는 아주 쉽게 떠올렸을 때만 고르세요.`
                      : "모범답안과 비교해 핵심을 빠짐없이 떠올렸으면 3 · Good, 일부만 떠올렸으면 2 · Hard, 거의 못 떠올렸으면 1 · Again 을 고르세요."
                  }
                />
              )}
            />
            {card.reviewTarget.segment && (
              <div className="flex flex-col justify-between gap-2 rounded-lg border border-indigo-200 bg-white p-3 text-xs sm:flex-row sm:items-center">
                <span>
                  🎯 복습할 강의 구간: {card.reviewTarget.segment.lectureId} · {formatTimestamp(card.reviewTarget.segment.startSec)}
                </span>
                <a
                  href={`https://www.youtube.com/watch?v=${card.reviewTarget.segment.videoId}&t=${card.reviewTarget.segment.startSec}s`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className={buttonVariants({ variant: "outline", size: "sm" })}
                >
                  YouTube 에서 구간 보기 ↗
                </a>
              </div>
            )}
          </div>
        )}
      </div>
      {submitted && card.followUps && <FollowUpSelfCheck followUps={card.followUps} />}
    </>
  );
}
