"use client";

import * as React from "react";
import Link from "next/link";
import { EIP_EXAM, subjectPassCount, totalPassCount } from "@/lib/eip/exam";
import { parseMcqRecords, rawMcqRecords, subscribeMcqRecords, type McqRecord } from "@/lib/eip/progress";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export type EipSubject = {
  id: string;
  name: string;
  items: { id: string; name: string; concept: number; quiz: number }[];
  concept: number;
  mcqIds: string[];
};

/** 최근 정답률이 의미 있으려면 최소 이만큼은 풀어야 한다. 그보다 적으면 판정하지 않는다. */
const MIN_ANSWERED = 5;

/**
 * 정보처리기사 필기 대시보드. 과목마다 카드 수와 이 브라우저에서 푼 4지선다의 최근 정답률을 보이고,
 * 과락선(40%)과 비교한다. 정답률은 문항마다 마지막 풀이 결과로 계산한다(lib/eip/progress.ts).
 * 실제 시험과 같은 조건의 과락·합격 판정은 모의고사에서 한다.
 */
export function EipDashboardView({ subjects }: { subjects: EipSubject[] }) {
  // 서버 렌더에는 기록이 없다(null). 브라우저에서만 localStorage 를 읽는다.
  const raw = React.useSyncExternalStore(subscribeMcqRecords, rawMcqRecords, () => null);
  const records = React.useMemo(() => (raw === null ? null : parseMcqRecords(raw)), [raw]);

  return (
    <div className="space-y-6" data-testid="eip-dashboard">
      <section className="space-y-2">
        <h1 className="text-xl font-bold tracking-tight text-slate-900 sm:text-2xl">정보처리기사 필기 대시보드</h1>
        <p className="text-xs text-slate-600 sm:text-sm">
          출제기준 2027.1.1~2029.12.31 · {EIP_EXAM.subjects}과목 × {EIP_EXAM.questionsPerSubject}문항 = {EIP_EXAM.subjects * EIP_EXAM.questionsPerSubject}
          문항, {EIP_EXAM.minutes}분
        </p>
        <div data-testid="eip-pass-rule" className="rounded-xl border border-amber-200 bg-amber-50 p-3 text-xs text-amber-950 sm:text-sm">
          합격 기준: 과목마다 <strong>40점 이상</strong>(20문항 중 {subjectPassCount}문항) <strong>그리고</strong> 전 과목 평균{" "}
          <strong>60점 이상</strong>(80문항 중 {totalPassCount}문항). 한 과목이라도 {subjectPassCount - 1}문항 이하면 평균과 관계없이 불합격(과락)입니다.
        </div>
        <div className="flex flex-wrap gap-2">
          <Link href="/eip/mock" className={buttonVariants({ variant: "primary", size: "sm" })} data-testid="eip-mock-link">
            모의고사 (120분)
          </Link>
          <Link href="/review" className={buttonVariants({ variant: "outline", size: "sm" })}>
            오늘의 복습
          </Link>
          <Link href={`/questions?topic=${EIP_EXAM.root}&type=quiz`} className={buttonVariants({ variant: "outline", size: "sm" })}>
            4지선다 전체 목록
          </Link>
        </div>
      </section>

      <section aria-label="과목별 현황" className="grid gap-4 lg:grid-cols-2">
        {subjects.map((s, i) => (
          <SubjectCard key={s.id} no={i + 1} subject={s} records={records} />
        ))}
      </section>

      <p className="text-xs text-slate-500">
        정답률은 이 기기의 브라우저에 남긴 풀이 기록(문항마다 마지막 결과)으로 계산합니다. 복습 일정(FSRS)은 서버가 따로 관리합니다.
      </p>
    </div>
  );
}

function SubjectCard({ no, subject, records }: { no: number; subject: EipSubject; records: Record<string, McqRecord> | null }) {
  const answered = records ? subject.mcqIds.filter((id) => records[id]) : [];
  const correct = records ? answered.filter((id) => records[id].correct).length : 0;
  const rate = answered.length ? correct / answered.length : null;
  const judged = rate !== null && answered.length >= MIN_ANSWERED;
  const atRisk = judged && rate < EIP_EXAM.subjectPassRatio;
  const quiz = subject.mcqIds.length;

  return (
    <Card data-testid={`eip-subject-${subject.id}`} data-status={!judged ? "none" : atRisk ? "risk" : "ok"}>
      <CardHeader className="space-y-1">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <CardTitle className="text-base">
            {no}과목 {subject.name.replace(/^\d과목\s*/, "")}
          </CardTitle>
          {!judged ? (
            <Badge variant="outline">기록 부족</Badge>
          ) : atRisk ? (
            <Badge variant="danger">과락 위험</Badge>
          ) : (
            <Badge variant="success">과락선 위</Badge>
          )}
        </div>
        <p className="text-xs text-slate-600">
          시험 {EIP_EXAM.questionsPerSubject}문항 · 과락선 {subjectPassCount}문항 · 준비된 카드: 개념 {subject.concept} · 4지선다 {quiz}
        </p>
      </CardHeader>
      <CardContent className="space-y-3">
        <div>
          <div className="mb-1 flex justify-between text-xs text-slate-700">
            <span>최근 정답률</span>
            <span data-testid="eip-subject-rate">
              {rate === null ? "아직 푼 문항 없음" : `${Math.round(rate * 100)}% (${correct}/${answered.length}문항, 전체 ${quiz}문항 중)`}
            </span>
          </div>
          <div
            className="relative h-3 overflow-hidden rounded-full bg-slate-100"
            role="meter"
            aria-label={`${subject.name} 최근 정답률`}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={rate === null ? 0 : Math.round(rate * 100)}
          >
            <div className={`h-full ${atRisk ? "bg-rose-500" : "bg-emerald-500"}`} style={{ width: `${Math.round((rate ?? 0) * 100)}%` }} />
            <div className="absolute inset-y-0 w-0.5 bg-slate-900" style={{ left: `${EIP_EXAM.subjectPassRatio * 100}%` }} title="과락선 40%" />
          </div>
          <p className="mt-1 text-[11px] text-slate-500">검은 선 = 과락선 40%. {MIN_ANSWERED}문항 이상 풀면 판정합니다.</p>
        </div>
        <ul className="space-y-1 text-xs">
          {subject.items.map((it) => (
            <li key={it.id} className="flex items-center justify-between gap-2">
              <Link href={`/questions?topic=${it.id}`} className="min-w-0 truncate text-slate-800 hover:text-indigo-700 hover:underline">
                {it.name}
              </Link>
              <span className="shrink-0 text-slate-500">
                개념 {it.concept} · 문제 {it.quiz}
              </span>
            </li>
          ))}
        </ul>
        <div className="flex flex-wrap gap-2">
          <Link href={`/questions?topic=${subject.id}&type=quiz`} className={buttonVariants({ variant: "outline", size: "sm" })}>
            이 과목 4지선다
          </Link>
          <Link href={`/questions?topic=${subject.id}&type=concept`} className={buttonVariants({ variant: "outline", size: "sm" })}>
            개념 카드
          </Link>
        </div>
      </CardContent>
    </Card>
  );
}
