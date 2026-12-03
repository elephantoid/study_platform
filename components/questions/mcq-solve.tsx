"use client";

import * as React from "react";
import Link from "next/link";
import type { CardView } from "@/lib/content/types";
import type { McqGradeResult } from "@/lib/content/grade";
import { submitMcq } from "@/app/questions/actions";
import { recordMcqResult } from "@/lib/eip/progress";
import { Markdown } from "@/components/common/markdown";
import { Button, buttonVariants } from "@/components/ui/button";

const MARK = ["①", "②", "③", "④", "⑤", "⑥"];

/**
 * 4지선다 풀이: 보기 선택 → 제출(서버 액션이 채점) → 정오와 해설. 정답·해설은 제출 전에는 브라우저에 없다
 * (CONTRACT §3.2). 채점 뒤 평가 영역은 부모가 `after` 로 그린다(문항 화면·복습 큐가 각자 저장 방식을 갖는다).
 */
export function McqSolve({
  card,
  after,
  onGraded,
  graded,
}: {
  card: CardView;
  after?: (r: McqGradeResult) => React.ReactNode;
  onGraded?: (r: McqGradeResult) => void;
  /** 이미 채점된 결과(부모가 보존). 있으면 그 상태로 보이고 다시 제출할 수 없다(복습 큐에서 카드를 오가도 오답 Again 고정이 유지된다). */
  graded?: McqGradeResult;
}) {
  const [choice, setChoice] = React.useState<number | null>(graded?.chosenIndex ?? null);
  const [own, setOwn] = React.useState<McqGradeResult | null>(null);
  const result = graded ?? own;
  const [pending, setPending] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const choices = card.choices ?? [];

  const submit = async () => {
    if (choice === null || pending || result || graded) return;
    setPending(true);
    setError(null);
    try {
      const res = await submitMcq(card.id, choice);
      if (res.ok) {
        setOwn(res.result);
        recordMcqResult(card.id, res.result.correct);
        onGraded?.(res.result);
      } else setError(res.message);
    } catch {
      setError("채점하지 못했습니다. 잠시 후 다시 시도하세요.");
    } finally {
      setPending(false);
    }
  };

  return (
    <div className="space-y-3" data-testid="mcq-solve">
      <fieldset className="space-y-2" disabled={Boolean(result) || pending}>
        <legend className="text-xs font-semibold text-slate-700">가장 알맞은 보기를 고르세요</legend>
        {choices.map((c, i) => {
          const isAnswer = result?.correctIndex === i;
          const isWrongPick = result && !result.correct && result.chosenIndex === i;
          const tone = isAnswer
            ? "border-emerald-500 bg-emerald-50"
            : isWrongPick
              ? "border-rose-500 bg-rose-50"
              : choice === i
                ? "border-indigo-600 bg-indigo-50/70"
                : "border-slate-200 bg-white";
          return (
            <label
              key={i}
              data-testid={`mcq-choice-${i}`}
              data-state={isAnswer ? "answer" : isWrongPick ? "wrong" : undefined}
              className={`flex cursor-pointer items-start gap-3 rounded-xl border p-3 text-sm ${tone}`}
            >
              <input type="radio" name={`mcq-${card.id}`} checked={choice === i} onChange={() => setChoice(i)} className="mt-1" />
              <span className="min-w-0 break-words">
                <span className="mr-1 font-semibold text-slate-500">{MARK[i]}</span>
                {c}
                {isAnswer && <span className="ml-2 text-xs font-bold text-emerald-800">정답</span>}
                {isWrongPick && <span className="ml-2 text-xs font-bold text-rose-800">내 답</span>}
              </span>
            </label>
          );
        })}
      </fieldset>

      {!result && (
        <div className="flex justify-end">
          <Button type="button" variant="primary" size="sm" disabled={choice === null || pending} onClick={() => void submit()} data-testid="mcq-submit-btn">
            {pending ? "채점 중…" : "답안 제출"}
          </Button>
        </div>
      )}
      {error && (
        <p role="alert" data-testid="mcq-error" className="text-xs font-semibold text-rose-700">
          {error}
        </p>
      )}

      {result && (
        <div
          data-testid="mcq-result"
          data-correct={result.correct ? "true" : "false"}
          className={`space-y-3 rounded-xl border p-4 ${result.correct ? "border-emerald-200 bg-emerald-50/40" : "border-rose-200 bg-rose-50/40"}`}
        >
          <p role="status" className={`text-sm font-bold ${result.correct ? "text-emerald-900" : "text-rose-900"}`}>
            {result.correct ? "✓ 정답입니다." : `✗ 오답입니다. 정답은 ${MARK[result.correctIndex]} 입니다.`}
          </p>
          <div data-testid="mcq-explanation" className="rounded-lg border border-slate-200 bg-white p-3">
            <p className="mb-1 text-xs font-bold text-slate-800">해설</p>
            <Markdown>{result.explanationMd}</Markdown>
          </div>
          {!result.correct && card.reviewTarget.cardId && (
            <Link
              href={`/questions/${card.reviewTarget.cardId}`}
              target="_blank"
              rel="noopener"
              data-testid="mcq-review-concept"
              className={buttonVariants({ variant: "outline", size: "sm" })}
            >
              관련 개념 카드 보기 (새 탭) ↗
            </Link>
          )}
          {after?.(result)}
        </div>
      )}
    </div>
  );
}
