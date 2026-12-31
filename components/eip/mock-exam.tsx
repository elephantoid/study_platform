"use client";

import * as React from "react";
import Link from "next/link";
import { gradeMock, type MockGradeItem } from "@/app/eip/mock/actions";
import type { ExamSpec } from "@/lib/content/types";
import { subjectPassCount } from "@/lib/eip/exam";
import { formatRemaining, scoreMock, type MockSubject, type MockVerdict } from "@/lib/eip/mock";
import { recordMcqResult } from "@/lib/eip/progress";
import { appendMock } from "@/lib/eip/history";
import { Markdown } from "@/components/common/markdown";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export type MockQuestion = { id: string; subjectId: string; promptMd: string; choices: string[]; conceptId?: string };

const MARK = ["①", "②", "③", "④", "⑤", "⑥"];

type Phase = "ready" | "running" | "grading" | "done";

/**
 * 정보처리기사 필기 모의고사. 시작하면 120분 타이머가 돌고, 시간이 끝나면 자동 제출한다.
 * 제출하면 서버 액션이 한꺼번에 채점하고, 과목별 점수·과락·합격 여부와 문항별 정답·해설을 보인다.
 * 결과는 이 브라우저의 풀이 기록(대시보드 정답률)에도 남긴다.
 */
export function MockExam({ seed, spec, subjects, questions }: { seed: number; spec: ExamSpec; subjects: MockSubject[]; questions: MockQuestion[] }) {
  const LIMIT_MS = spec.minutes * 60 * 1000;
  const [phase, setPhase] = React.useState<Phase>("ready");
  const [answers, setAnswers] = React.useState<Record<string, number>>({});
  const [deadline, setDeadline] = React.useState<number | null>(null);
  const [now, setNow] = React.useState(0);
  const [confirming, setConfirming] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [graded, setGraded] = React.useState<{ items: Map<string, MockGradeItem>; verdict: MockVerdict } | null>(null);
  const submitted = React.useRef(false);

  const byId = React.useMemo(() => new Map(questions.map((q) => [q.id, q])), [questions]);
  const numbered = React.useMemo(() => subjects.flatMap((s) => s.questionIds.map((id) => byId.get(id)!).filter(Boolean)), [subjects, byId]);
  const answered = Object.keys(answers).length;
  const remaining = deadline === null ? LIMIT_MS : deadline - now;
  const official = subjects.length === spec.subjects && subjects.every((s) => s.questionIds.length === spec.questionsPerSubject);

  const submit = React.useCallback(async () => {
    if (submitted.current) return;
    submitted.current = true;
    setConfirming(false);
    setPhase("grading");
    setError(null);
    try {
      const res = await gradeMock(numbered.map((q) => ({ id: q.id, choice: answers[q.id] ?? null })));
      if (!res.ok) throw new Error(res.message);
      const items = new Map(res.items.map((i) => [i.id, i]));
      const correct = new Set(res.items.filter((i) => i.result?.correct).map((i) => i.id));
      for (const i of res.items) if (i.choice !== null && i.result) recordMcqResult(i.id, i.result.correct);
      const answeredIds = new Set(res.items.filter((i) => i.choice !== null).map((i) => i.id));
      const verdict = scoreMock(spec, subjects, correct, answeredIds);
      // 합격 준비도(lib/eip/readiness.ts)가 읽는 모의고사 기록. 미완료 회차도 남기되 준비도 계산에서는 뺀다.
      appendMock({
        at: new Date().toISOString(),
        seed,
        status: verdict.status,
        average: verdict.average,
        subjects: verdict.subjects.filter((r) => r.total).map((r) => ({ id: r.id, name: r.name, score: r.score })),
      });
      setGraded({ items, verdict });
      setPhase("done");
      window.scrollTo({ top: 0 });
    } catch (e) {
      submitted.current = false;
      setPhase("running");
      setError(e instanceof Error ? e.message : "채점하지 못했습니다.");
    }
  }, [answers, numbered, subjects, spec, seed]);

  const submitRef = React.useRef(submit);
  React.useEffect(() => {
    submitRef.current = submit;
  }, [submit]);

  React.useEffect(() => {
    if (phase !== "running" || deadline === null) return;
    const t = window.setInterval(() => {
      const n = Date.now();
      setNow(n);
      if (n >= deadline) void submitRef.current(); // 시간이 끝나면 자동 제출
    }, 1000);
    return () => window.clearInterval(t);
  }, [phase, deadline]);

  const start = () => {
    const t = Date.now();
    setNow(t);
    setDeadline(t + LIMIT_MS);
    setPhase("running");
  };

  if (numbered.length === 0) {
    return (
      <p data-testid="mock-empty" className="rounded-xl border border-slate-200 bg-white p-6 text-sm text-slate-700">
        아직 모의고사에 낼 4지선다 문항이 없습니다.
      </p>
    );
  }

  return (
    <div className="space-y-6" data-testid="mock-exam" data-phase={phase}>
      <section className="space-y-2">
        <h1 className="text-xl font-bold tracking-tight text-slate-900 sm:text-2xl">{spec.name} 모의고사</h1>
        <p className="text-xs text-slate-600 sm:text-sm">
          과목마다 {spec.choiceCount}지선다 {spec.questionsPerSubject}문항, 제한 시간 {spec.minutes}분. 과목별 {subjectPassCount(spec)}문항(
          {Math.round(spec.subjectPassRatio * 100)}점) 미만이면 과락, 평균 {Math.round(spec.averagePassRatio * 100)}점 이상이면 합격입니다. 시험지 번호 #{seed}
        </p>
        {!official && (
          <p data-testid="mock-partial-notice" className="rounded-xl border border-amber-200 bg-amber-50 p-3 text-xs text-amber-950">
            지금은 준비된 문항이 있는 과목만 출제합니다({subjects.filter((s) => s.questionIds.length).length}과목, {numbered.length}문항). 실제 시험({spec.subjects}과목 ×{" "}
            {spec.questionsPerSubject}문항)과 조건이 달라 참고용 판정입니다.
          </p>
        )}
      </section>

      {phase === "done" && graded && <Result verdict={graded.verdict} seed={seed} />}

      <div
        className="sticky top-0 z-10 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-200 bg-white/95 p-3 shadow-sm backdrop-blur"
        data-testid="mock-toolbar"
      >
        <span className="text-sm font-semibold text-slate-900" data-testid="mock-timer" role="timer" aria-live="off">
          ⏱ {phase === "done" ? "종료" : formatRemaining(remaining)}
        </span>
        <span className="text-xs text-slate-600" data-testid="mock-progress">
          답한 문항 {answered} / {numbered.length}
        </span>
        {phase === "ready" && (
          <Button type="button" variant="primary" size="sm" onClick={start} data-testid="mock-start">
            시험 시작
          </Button>
        )}
        {phase === "running" && !confirming && (
          <Button type="button" variant="primary" size="sm" onClick={() => setConfirming(true)} data-testid="mock-submit">
            답안 제출
          </Button>
        )}
        {phase === "running" && confirming && (
          <span className="flex flex-wrap items-center gap-2 text-xs" data-testid="mock-confirm">
            {answered < numbered.length ? `${numbered.length - answered}문항을 답하지 않았습니다.` : "모든 문항에 답했습니다."} 제출할까요?
            <Button type="button" variant="primary" size="sm" onClick={() => void submit()} data-testid="mock-confirm-yes">
              제출
            </Button>
            <Button type="button" variant="outline" size="sm" onClick={() => setConfirming(false)}>
              계속 풀기
            </Button>
          </span>
        )}
        {phase === "grading" && <span className="text-xs text-slate-600">채점 중…</span>}
        {phase === "done" && (
          <Link href={`/eip/mock?seed=${(seed % 999_983) + 1}`} className={buttonVariants({ variant: "outline", size: "sm" })} data-testid="mock-new">
            새 시험지
          </Link>
        )}
      </div>
      {error && (
        <p role="alert" className="text-xs font-semibold text-rose-700">
          {error}
        </p>
      )}

      {phase === "ready" ? (
        <p className="rounded-xl border border-slate-200 bg-slate-50 p-4 text-sm text-slate-700">
          준비되면 「시험 시작」을 누르세요. 시작하면 문항이 보이고 {spec.minutes}분 타이머가 돌아갑니다. 시간이 끝나면 자동으로 제출됩니다.
        </p>
      ) : (
        subjects
          .filter((s) => s.questionIds.length)
          .map((s) => (
            <section key={s.id} aria-label={s.name} className="space-y-3" data-testid={`mock-subject-${s.id}`}>
              <h2 className="text-base font-bold text-slate-900">{s.name}</h2>
              {s.questionIds.map((id) => {
                const q = byId.get(id);
                if (!q) return null;
                const no = numbered.indexOf(q) + 1;
                return (
                  <QuestionCard
                    key={id}
                    no={no}
                    q={q}
                    choice={answers[id]}
                    disabled={phase !== "running"}
                    graded={graded?.items.get(id)}
                    onChoose={(c) => setAnswers((p) => ({ ...p, [id]: c }))}
                  />
                );
              })}
            </section>
          ))
      )}
    </div>
  );
}

const VERDICT = {
  pass: { label: "합격", color: "text-emerald-800" },
  fail: { label: "불합격", color: "text-rose-800" },
  incomplete: { label: "미완료 (판정 없음)", color: "text-slate-800" },
} as const;

function Result({ verdict, seed }: { verdict: MockVerdict; seed: number }) {
  return (
    <Card data-testid="mock-result" data-status={verdict.status}>
      <CardHeader className="space-y-1">
        <CardTitle className={`text-lg ${VERDICT[verdict.status].color}`}>
          {VERDICT[verdict.status].label} · 평균 {verdict.average}점
        </CardTitle>
        <p className="text-xs text-slate-600" data-testid="mock-reason">
          {verdict.reason}
        </p>
      </CardHeader>
      <CardContent>
        <table className="w-full text-left text-xs sm:text-sm" data-testid="mock-score-table">
          <thead>
            <tr className="border-b border-slate-200 text-slate-500">
              <th className="py-1 font-medium">과목</th>
              <th className="py-1 font-medium">맞힌 문항</th>
              <th className="py-1 font-medium">점수</th>
              <th className="py-1 font-medium">판정</th>
            </tr>
          </thead>
          <tbody>
            {verdict.subjects
              .filter((r) => r.total)
              .map((r) => (
                <tr key={r.id} className="border-b border-slate-100" data-testid={`mock-score-${r.id}`} data-failed={r.failed ? "true" : "false"}>
                  <td className="py-1.5 pr-2">{r.name}</td>
                  <td className="py-1.5">
                    {r.correct} / {r.total}
                  </td>
                  <td className="py-1.5">{r.score}</td>
                  <td className="py-1.5">{r.failed ? <Badge variant="danger">과락</Badge> : <Badge variant="success">통과</Badge>}</td>
                </tr>
              ))}
          </tbody>
        </table>
        <p className="mt-2 text-[11px] text-slate-500">아래 문항마다 정답과 해설이 열려 있습니다. 시험지 #{seed}</p>
        <Link href="/eip/weak" className="mt-2 inline-block text-xs font-semibold text-indigo-700 hover:underline" data-testid="mock-weak-link">
          오답노트·합격 준비도 보기 →
        </Link>
      </CardContent>
    </Card>
  );
}

function QuestionCard({
  no,
  q,
  choice,
  disabled,
  graded,
  onChoose,
}: {
  no: number;
  q: MockQuestion;
  choice: number | undefined;
  disabled: boolean;
  graded?: MockGradeItem;
  onChoose: (c: number) => void;
}) {
  const r = graded?.result;
  return (
    <div
      className={`space-y-2 rounded-xl border bg-white p-4 ${r ? (r.correct ? "border-emerald-300" : "border-rose-300") : "border-slate-200"}`}
      data-testid={`mock-q-${q.id}`}
      data-correct={r ? (r.correct ? "true" : "false") : undefined}
    >
      <div className="flex items-start gap-2">
        <span className="shrink-0 text-sm font-bold text-slate-500">{no}.</span>
        <Markdown className="min-w-0 text-sm text-slate-900">{q.promptMd}</Markdown>
      </div>
      <fieldset disabled={disabled} className="space-y-1.5">
        <legend className="sr-only">{no}번 보기</legend>
        {q.choices.map((c, i) => {
          const isAnswer = r?.correctIndex === i;
          const isWrongPick = r && !r.correct && choice === i;
          return (
            <label
              key={i}
              className={`flex cursor-pointer items-start gap-2 rounded-lg border px-3 py-2 text-sm ${
                isAnswer ? "border-emerald-500 bg-emerald-50" : isWrongPick ? "border-rose-500 bg-rose-50" : choice === i ? "border-indigo-600 bg-indigo-50/70" : "border-slate-200"
              }`}
            >
              <input type="radio" name={`mock-${q.id}`} checked={choice === i} onChange={() => onChoose(i)} className="mt-1" data-testid={`mock-choice-${q.id}-${i}`} />
              <span className="min-w-0 break-words">
                <span className="mr-1 font-semibold text-slate-500">{MARK[i]}</span>
                {c}
              </span>
            </label>
          );
        })}
      </fieldset>
      {r && (
        <details className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-sm" open={!r.correct}>
          <summary className="cursor-pointer text-xs font-semibold text-slate-800">
            {r.correct ? "✓ 정답" : choice === undefined ? `미응답 · 정답 ${MARK[r.correctIndex]}` : `✗ 오답 · 정답 ${MARK[r.correctIndex]}`} — 해설
          </summary>
          <div className="mt-2">
            <Markdown>{r.explanationMd}</Markdown>
            {!r.correct && q.conceptId && (
              <Link href={`/questions/${q.conceptId}`} className="mt-2 inline-block text-xs font-semibold text-indigo-700 hover:underline">
                관련 개념 카드 보기 →
              </Link>
            )}
          </div>
        </details>
      )}
    </div>
  );
}
