"use client";

import * as React from "react";
import { revealRubric } from "@/app/questions/actions";
import { selfGrade, type OpenRubric, type SelfGrade } from "@/lib/content/self-grade";
import { Badge } from "@/components/ui/badge";

const VERDICT_LABEL: Record<SelfGrade["verdict"], string> = { pass: "통과 (pass)", partial: "부분 (partial)", fail: "미달 (fail)" };
const VERDICT_STYLE: Record<SelfGrade["verdict"], string> = {
  pass: "border-emerald-300 bg-emerald-50 text-emerald-950",
  partial: "border-amber-300 bg-amber-50 text-amber-950",
  fail: "border-rose-300 bg-rose-50 text-rose-950",
};
const RATING_LABEL = { 1: "1 · Again", 2: "2 · Hard", 3: "3 · Good" } as const;

// 행 전체가 라벨이라 클릭 영역이 넓다(최소 44px). 체크 상태는 체크박스 모양과 굵기로 함께 보인다.
const ROW = "flex min-h-11 cursor-pointer items-start gap-2.5 rounded-lg px-2 py-2 text-sm text-slate-800 hover:bg-slate-50";
const BOX = "mt-0.5 size-4 shrink-0 accent-indigo-600";

function toggle<T>(set: ReadonlySet<T>, v: T): Set<T> {
  const next = new Set(set);
  if (next.has(v)) next.delete(v);
  else next.add(v);
  return next;
}

/**
 * 답안 제출 뒤 rubric 을 받아 학습자가 직접 표시하는 자가 채점 (lib/content/self-grade.ts, GRADER.md §3 규칙).
 * 아무것도 표시하지 않으면 0 점이다. 결과는 FSRS 평점 제안으로만 쓰고 저장하지 않는다.
 * after: 그 아래 그릴 것(평가 버튼). rubric 이 없거나 못 불러와도 grade=null 로 그린다.
 */
export function RubricSelfGrade({ cardId, after }: { cardId: string; after: (g: SelfGrade | null) => React.ReactNode }) {
  const [rubric, setRubric] = React.useState<OpenRubric | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [criteria, setCriteria] = React.useState<ReadonlySet<string>>(new Set());
  const [deductions, setDeductions] = React.useState<ReadonlySet<number>>(new Set());
  const [mustHave, setMustHave] = React.useState<ReadonlySet<number>>(new Set());

  React.useEffect(() => {
    let live = true;
    revealRubric(cardId)
      .then((res) => {
        if (!live) return;
        if (res.ok) setRubric(res.rubric);
        else setError(res.message);
      })
      .catch(() => live && setError("채점 기준을 불러오지 못했습니다."));
    return () => {
      live = false;
    };
  }, [cardId]);

  const grade = rubric ? selfGrade(rubric, { criteria, deductions, mustHave }) : null;

  if (!rubric || !grade)
    return (
      <>
        <p className="text-xs text-slate-600">{error ?? "채점 기준을 불러오는 중…"}</p>
        {after(null)}
      </>
    );

  return (
    <>
      <section data-testid="rubric-self-grade" aria-labelledby={`rubric-${cardId}`} className="space-y-4 rounded-lg border border-slate-200 bg-white p-3">
        <div className="flex flex-wrap items-center gap-2">
          <h3 id={`rubric-${cardId}`} className="text-xs font-bold text-slate-800">
            채점 기준 (루브릭)
          </h3>
          <Badge variant="outline">자가 채점 · AI 채점 아님</Badge>
        </div>
        <p className="text-xs text-pretty break-keep text-slate-600">모범답안과 비교해 내 답이 충족한 항목만 표시하세요. 표시하지 않은 항목은 0점입니다.</p>

        {rubric.mustHave.length > 0 && (
          <fieldset className="space-y-1">
            <legend className="mb-1 text-xs font-semibold text-slate-700">꼭 들어가야 할 개념 (하나라도 빠지면 최대 부분 점수)</legend>
            {rubric.mustHave.map((m, i) => (
              <label key={m} className={ROW}>
                <input type="checkbox" className={BOX} checked={mustHave.has(i)} onChange={() => setMustHave((s) => toggle(s, i))} data-testid={`rubric-musthave-${i}`} />
                <span className={mustHave.has(i) ? "font-semibold" : undefined}>{m}</span>
              </label>
            ))}
          </fieldset>
        )}

        <fieldset className="space-y-1">
          <legend className="mb-1 text-xs font-semibold text-slate-700">채점 항목</legend>
          {rubric.criteria.map((c) => (
            <label key={c.id} className={ROW}>
              <input type="checkbox" className={BOX} checked={criteria.has(c.id)} onChange={() => setCriteria((s) => toggle(s, c.id))} data-testid={`rubric-criterion-${c.id}`} />
              <span className={`flex-1 text-pretty break-keep ${criteria.has(c.id) ? "font-semibold" : ""}`}>{c.desc}</span>
              <span className="shrink-0 text-xs font-semibold tabular-nums text-indigo-800">+{c.points}</span>
            </label>
          ))}
        </fieldset>

        {rubric.deductions.length > 0 && (
          <fieldset className="space-y-1">
            <legend className="mb-1 text-xs font-semibold text-slate-700">감점 (해당하면 표시)</legend>
            {rubric.deductions.map((d, i) => (
              <label key={d.desc} className={ROW}>
                <input type="checkbox" className={BOX} checked={deductions.has(i)} onChange={() => setDeductions((s) => toggle(s, i))} data-testid={`rubric-deduction-${i}`} />
                <span className={`flex-1 text-pretty break-keep ${deductions.has(i) ? "font-semibold" : ""}`}>{d.desc}</span>
                <span className="shrink-0 text-xs font-semibold tabular-nums text-rose-800">{d.points}</span>
              </label>
            ))}
          </fieldset>
        )}

        <div data-testid="rubric-self-grade-result" role="status" className={`space-y-1 rounded-lg border p-3 text-sm ${VERDICT_STYLE[grade.verdict]}`}>
          <p className="font-bold">
            자가 채점 <span className="tabular-nums">{grade.score} / {grade.maxScore}</span>점 · {VERDICT_LABEL[grade.verdict]}
          </p>
          {grade.mustHaveMissing.length > 0 && <p className="text-xs break-keep">빠진 필수 개념: {grade.mustHaveMissing.join(", ")}</p>}
          <p className="text-xs">제안 평점: {RATING_LABEL[grade.suggestedRating]} (최종 평점은 아래에서 직접 고릅니다)</p>
        </div>
      </section>
      {after(grade)}
    </>
  );
}
