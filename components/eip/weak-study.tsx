"use client";

import * as React from "react";
import Link from "next/link";
import { loadWeakCard } from "@/app/eip/weak/actions";
import type { CardView, ExamSpec } from "@/lib/content/types";
import { parseHistory, parseMocks, rawHistory, rawMocks, subscribeHistory } from "@/lib/eip/history";
import { READINESS_RULE, readiness } from "@/lib/eip/readiness";
import { detailStats, weakQueue, wrongNote, CLEAR_STREAK, INTERVAL_DAYS, type QueueItem } from "@/lib/eip/weak";
import { Markdown } from "@/components/common/markdown";
import { McqSolve } from "@/components/questions/mcq-solve";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export type WeakCard = { id: string; details: string[]; subject: string; prompt: string };
type DetailInfo = { ref: string; subject: string; item: string; name: string };

const SET_SIZE = 20;
const REASON = { wrong: "최근 오답", due: "복습 때", new: "처음" } as const;

const pct = (r: number | null) => (r === null ? "–" : `${Math.floor(r * 1000) / 10}%`);

/**
 * 약점 학습 화면. 풀이 기록(이 브라우저)으로 합격 준비도·약점 우선 연습·세부항목별 정답률·오답노트를 만든다.
 * 규칙은 순수 함수(lib/eip/weak.ts, lib/eip/readiness.ts)에 있고 여기서는 그리기만 한다.
 */
export function WeakStudy({ spec, bank, details, seed }: { spec: ExamSpec; bank: WeakCard[]; details: DetailInfo[]; seed: number }) {
  const rawH = React.useSyncExternalStore(subscribeHistory, rawHistory, () => null);
  const rawM = React.useSyncExternalStore(subscribeHistory, rawMocks, () => null);
  const history = React.useMemo(() => (rawH === null ? null : parseHistory(rawH)), [rawH]);
  const mocks = React.useMemo(() => (rawM === null ? null : parseMocks(rawM)), [rawM]);
  const byId = React.useMemo(() => new Map(bank.map((b) => [b.id, b])), [bank]);
  const info = React.useMemo(() => new Map(details.map((d) => [d.ref, d])), [details]);

  // 연습 세트는 「시작」을 누른 순간의 기록으로 한 번 정한다(풀면서 순서가 바뀌지 않게).
  const [queue, setQueue] = React.useState<QueueItem[] | null>(null);
  const [pos, setPos] = React.useState(0);
  // 불러온 문항(id 로 묶어 둔다: 다음 문항으로 넘어가면 id 가 달라 자동으로 '불러오는 중'이 된다)
  const [loaded, setLoaded] = React.useState<{ id: string; card: CardView | null } | null>(null);

  const start = () => {
    setQueue(weakQueue(bank, history ?? {}, Date.now(), SET_SIZE, seed));
    setPos(0);
  };
  const current = queue?.[pos];
  React.useEffect(() => {
    if (!current) return;
    let live = true;
    const id = current.id;
    loadWeakCard(id).then(
      (c) => live && setLoaded({ id, card: c }),
      () => live && setLoaded({ id, card: null })
    );
    return () => {
      live = false;
    };
  }, [current]);
  const card = loaded && current && loaded.id === current.id ? loaded.card : undefined;
  const loadError = card === null;

  if (history === null || mocks === null) {
    return <p className="text-sm text-slate-600">기록을 불러오는 중…</p>;
  }

  const ready = readiness(mocks);
  const stats = detailStats(bank, history);
  const notes = wrongNote(history).filter((n) => byId.has(n.id));
  const answeredStats = stats.filter((s) => s.answered > 0);

  return (
    <div className="space-y-6" data-testid="eip-weak">
      <section className="space-y-2">
        <h1 className="text-xl font-bold tracking-tight text-slate-900 sm:text-2xl">{spec.name} 약점 학습</h1>
        <p className="text-xs text-slate-600 sm:text-sm">
          이 브라우저에 남은 풀이 기록으로 계산합니다. 문항 화면·모의고사·이 화면에서 푼 결과가 모두 쌓입니다.
        </p>
        <div className="flex flex-wrap gap-2">
          <Link href="/roles/eip" className={buttonVariants({ variant: "outline", size: "sm" })}>
            대시보드
          </Link>
          <Link href="/eip/mock" className={buttonVariants({ variant: "outline", size: "sm" })}>
            모의고사
          </Link>
        </div>
      </section>

      <Card data-testid="eip-readiness" data-ready={ready.ready ? "true" : "false"}>
        <CardHeader className="space-y-1">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <CardTitle className="text-base">합격 준비도</CardTitle>
            {ready.ready ? <Badge variant="success">준비 완료</Badge> : <Badge variant="outline">준비 중</Badge>}
          </div>
          <p className="text-xs text-slate-600">
            기준: 최근 모의고사 {READINESS_RULE.window}회가 모두 평균 {READINESS_RULE.minAverage}점 이상이고 전 과목 {READINESS_RULE.minSubject}점 이상
            (실제 합격선 매 과목 {Math.round(spec.subjectPassRatio * 100)}점·평균 {Math.round(spec.averagePassRatio * 100)}점에 여유를 둔 값). 모든 문항에 답한 회차만 셉니다.
          </p>
        </CardHeader>
        <CardContent className="space-y-2">
          <p className="text-sm text-slate-800" data-testid="eip-readiness-reason">
            {ready.reason}
          </p>
          {ready.recent.length > 0 && (
            <ul className="space-y-1 text-xs">
              {ready.recent.map((r, i) => (
                <li key={r.at} className="flex flex-wrap items-center gap-2">
                  {ready.meets[i] ? <Badge variant="success">기준 충족</Badge> : <Badge variant="danger">미달</Badge>}
                  <span>
                    {r.at.slice(0, 10)} · 평균 {r.average}점 · 최저 과목 {Math.min(...r.subjects.map((s) => s.score))}점 · 시험지 #{r.seed}
                  </span>
                </li>
              ))}
            </ul>
          )}
        </CardContent>
      </Card>

      <Card data-testid="eip-weak-practice">
        <CardHeader className="space-y-1">
          <CardTitle className="text-base">약점 우선 연습 ({SET_SIZE}문항)</CardTitle>
          <p className="text-xs text-slate-600">
            순서: 최근에 틀린 문항 → 복습 때가 된 문항(연속 정답 {INTERVAL_DAYS.slice(1).join("·")}일 간격) → 아직 안 푼 문항. 같은 묶음 안에서는 정답률이 낮은 세부항목이
            먼저입니다.
          </p>
        </CardHeader>
        <CardContent className="space-y-3">
          {!queue ? (
            <Button type="button" variant="primary" size="sm" onClick={start} data-testid="eip-weak-start">
              연습 시작
            </Button>
          ) : queue.length === 0 ? (
            <p className="text-sm text-slate-700">지금 다시 볼 문항이 없습니다. 모든 문항이 복습 간격 안에 있습니다.</p>
          ) : !current ? (
            <div className="space-y-2">
              <p className="text-sm text-slate-800">이번 세트를 마쳤습니다.</p>
              <Button type="button" variant="primary" size="sm" onClick={start}>
                새 세트
              </Button>
            </div>
          ) : (
            <div className="space-y-3" data-testid="eip-weak-current" data-reason={current.reason}>
              <div className="flex flex-wrap items-center gap-2 text-xs text-slate-600">
                <span className="font-semibold">
                  {pos + 1} / {queue.length}
                </span>
                <Badge variant={current.reason === "wrong" ? "danger" : current.reason === "due" ? "warning" : "outline"}>{REASON[current.reason]}</Badge>
                <span>{byId.get(current.id)?.subject}</span>
                {byId.get(current.id)?.details.map((d) => (
                  <span key={d}>· {info.get(d)?.name ?? d}</span>
                ))}
              </div>
              {loadError ? (
                <p className="text-sm text-rose-700">문항을 불러오지 못했습니다.</p>
              ) : card === undefined ? (
                <p className="text-sm text-slate-600">불러오는 중…</p>
              ) : (
                <div className="space-y-3">
                  <Markdown className="text-sm text-slate-900">{card.promptMd}</Markdown>
                  <McqSolve key={card.id} card={card} />
                </div>
              )}
              <Button type="button" variant="outline" size="sm" onClick={() => setPos((p) => p + 1)} data-testid="eip-weak-next">
                다음 문항
              </Button>
            </div>
          )}
        </CardContent>
      </Card>

      <Card data-testid="eip-detail-stats">
        <CardHeader className="space-y-1">
          <CardTitle className="text-base">세부항목별 정답률 (약한 순)</CardTitle>
          <p className="text-xs text-slate-600">
            문항마다 마지막 풀이 결과로 셉니다. 푼 세부항목 {answeredStats.length} / {stats.length}.
          </p>
        </CardHeader>
        <CardContent>
          {answeredStats.length === 0 ? (
            <p className="text-sm text-slate-700">아직 푼 문항이 없습니다.</p>
          ) : (
            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs sm:text-sm">
                <thead>
                  <tr className="border-b border-slate-200 text-slate-500">
                    <th className="py-1 pr-2 font-medium">세부항목</th>
                    <th className="py-1 pr-2 font-medium">정답률</th>
                    <th className="py-1 font-medium">푼 문항</th>
                  </tr>
                </thead>
                <tbody>
                  {answeredStats.map((s) => {
                    const d = info.get(s.detail);
                    const risk = s.rate !== null && s.rate < spec.subjectPassRatio;
                    return (
                      <tr key={s.detail} className="border-b border-slate-100" data-testid={`eip-detail-${s.detail}`} data-risk={risk ? "true" : "false"}>
                        <td className="py-1.5 pr-2">
                          <span className="text-slate-500">{s.detail}</span> {d ? `${d.item} › ${d.name}` : ""}
                        </td>
                        <td className={`py-1.5 pr-2 font-semibold ${risk ? "text-rose-700" : "text-slate-800"}`}>{pct(s.rate)}</td>
                        <td className="py-1.5">
                          {s.correct}/{s.answered} (전체 {s.total})
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            </div>
          )}
        </CardContent>
      </Card>

      <Card data-testid="eip-wrong-note">
        <CardHeader className="space-y-1">
          <CardTitle className="text-base">오답노트 ({notes.length})</CardTitle>
          <p className="text-xs text-slate-600">한 번이라도 틀린 문항 중, 그 뒤로 {CLEAR_STREAK}번 연속 맞히지 않은 문항입니다. 최근에 틀린 순.</p>
        </CardHeader>
        <CardContent>
          {notes.length === 0 ? (
            <p className="text-sm text-slate-700">오답노트가 비어 있습니다.</p>
          ) : (
            <ul className="space-y-2 text-sm">
              {notes.map((n) => {
                const b = byId.get(n.id)!;
                return (
                  <li key={n.id} className="rounded-lg border border-slate-200 p-2" data-testid={`eip-wrong-${n.id}`}>
                    <Link href={`/questions/${n.id}`} className="text-slate-900 hover:text-indigo-700 hover:underline">
                      {b.prompt}
                    </Link>
                    <p className="mt-1 text-[11px] text-slate-500">
                      {b.subject} · 틀린 횟수 {n.wrongCount} · 그 뒤 연속 정답 {n.streak} · 마지막 오답 {n.lastWrongAt.slice(0, 10)}
                    </p>
                  </li>
                );
              })}
            </ul>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
