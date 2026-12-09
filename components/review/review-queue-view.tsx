"use client";

import * as React from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import type { CardView, FsrsRating, ReviewResult, ReviewState, ReviewStats, RoleId } from "@/lib/content/types";
import { ROLE_IDS, ROLE_NAMES } from "@/lib/content/types";
import { submitReview } from "@/app/review/actions";
import { formatDueAt } from "@/lib/format";
import { AttributionBadge } from "@/components/common/attribution-badge";
import { AuthGateBanner } from "@/components/common/auth-gate-banner";
import { Markdown } from "@/components/common/markdown";
import { useDemoSession } from "@/components/layout/demo-session";
import { SelfRating } from "@/components/questions/self-rating";
import { McqSolve } from "@/components/questions/mcq-solve";
import type { McqGradeResult } from "@/lib/content/grade";
import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Card, CardContent, CardHeader } from "@/components/ui/card";

/** dueLabel 은 서버에서 만든 문자열이다 (서버·브라우저 시간대 차이로 하이드레이션이 어긋나지 않게). */
export type ReviewItem = {
  dueLabel: string;
  topicName: string;
  card: CardView;
  state?: ReviewState;
};

const STATE_LABEL: Record<ReviewState, string> = {
  new: "새 카드",
  learning: "학습 중",
  review: "복습",
  relearning: "다시 학습",
};

function Header({ subtitle }: { subtitle: string }) {
  return (
    <div>
      <h1 className="text-xl font-bold tracking-tight text-slate-900 sm:text-2xl">오늘의 복습 큐</h1>
      <p className="text-xs text-slate-600 sm:text-sm">{subtitle}</p>
    </div>
  );
}

function EmptyState({ children }: { children?: React.ReactNode }) {
  return (
    <div data-testid="review-empty-state" className="space-y-3 rounded-xl border border-slate-200 bg-white p-6 text-center text-sm text-slate-600">
      <p>
        오늘 복습할 카드가 없습니다.{" "}
        <Link href="/questions" className="font-semibold text-indigo-600 hover:underline">
          문항 목록
        </Link>
        에서 새 카드를 공부해 보세요.
      </p>
      {children}
    </div>
  );
}

/**
 * 파일 모드(STUDY_API_URL 없음): 저장소가 없어 기록하지 않는 데모. 화면에 그렇게 밝힌다.
 * 정답(해설·모범답안)은 기본으로 숨긴다. 떠올린 뒤 펼쳐야 평점을 고를 수 있다.
 */
export function ReviewQueueView({ demoItems }: { demoItems: ReviewItem[] }) {
  const { isLoggedIn } = useDemoSession();
  const items = isLoggedIn ? demoItems : [];
  const [index, setIndex] = React.useState(0);
  const [answerShown, setAnswerShown] = React.useState(false);
  const [ratings, setRatings] = React.useState<Record<string, FsrsRating>>({});
  const [graded, setGraded] = React.useState<Record<string, McqGradeResult>>({});

  const go = (i: number) => {
    setIndex(i);
    setAnswerShown(false);
  };
  const pos = Math.min(index, items.length - 1);
  const g = items.length ? graded[items[pos].card.id] : undefined;

  return (
    <div className="space-y-6">
      <Header subtitle="떠올려 본 뒤 정답을 펼치고 FSRS 1–4 로 자가 평가합니다." />
      <p data-testid="review-file-mode-notice" className="rounded-xl border border-slate-200 bg-slate-50 p-3 text-xs text-slate-700 sm:text-sm">
        복습 기록 저장은 복습 API(서버, <code>STUDY_API_URL</code>)에 연결했을 때만 됩니다. 지금은 파일 모드라 아래 큐는 저장되지 않는 데모입니다.
      </p>

      {!isLoggedIn && <AuthGateBanner actionLabel="FSRS 복습" />}

      {items.length === 0 ? (
        <EmptyState />
      ) : (
        <>
          <CardNav done={items.map((i) => Boolean(ratings[i.card.id]))} position={pos} onSelect={go} />
          <ReviewCard
            item={items[pos]}
            position={pos}
            total={items.length}
            answerShown={answerShown}
            onToggleAnswer={() => setAnswerShown((v) => !v)}
            onMcqGraded={(r) => setGraded((p) => (p[r.questionId] ? p : { ...p, [r.questionId]: r }))}
            mcqGraded={graded[items[pos].card.id]}
          >
            <SelfRating
              disabled={items[pos].card.type === "mcq" ? !g : !answerShown}
              allowed={g && !g.correct ? [1] : undefined}
              note={g && !g.correct ? "오답이라 평점은 1 · Again 으로 고정됩니다." : undefined}
              value={ratings[items[pos].card.id] ?? null}
              onRate={(r) => setRatings((p) => ({ ...p, [items[pos].card.id]: r }))}
            />
            {ratings[items[pos].card.id] !== undefined && pos < items.length - 1 && (
              <div className="flex justify-end">
                <Button type="button" variant="primary" size="sm" onClick={() => go(pos + 1)}>
                  다음 복습 카드 →
                </Button>
              </div>
            )}
          </ReviewCard>
        </>
      )}
    </div>
  );
}

/**
 * API 모드: 서버(docs/API.md §4)가 고른 오늘의 큐. 평가는 Server Action 으로 저장되고 다음 복습 시각은 서버가 정한다.
 * 혼자 쓰는 앱이라 로그인이 없다 (단일 사용자).
 */
/** 큐 범위(직무) 선택. 링크라서 새로고침·공유해도 같은 범위가 유지된다. 활성 항목은 색과 굵기·테두리로 함께 구분한다. */
function RoleScope({ role }: { role?: RoleId }) {
  const chip = "inline-flex min-h-9 items-center rounded-lg border px-3 text-xs break-keep focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500";
  const on = "border-indigo-600 bg-indigo-50 font-bold text-indigo-950 ring-1 ring-inset ring-indigo-600";
  const off = "border-slate-200 bg-white font-medium text-slate-700 hover:bg-slate-50";
  return (
    <nav aria-label="복습 범위" data-testid="review-role-scope" className="flex flex-wrap gap-1.5">
      {[undefined, ...ROLE_IDS].map((r) => (
        <Link key={r ?? "all"} href={r ? `/review?role=${r}` : "/review"} aria-current={r === role ? "page" : undefined} className={`${chip} ${r === role ? on : off}`}>
          {r ? ROLE_NAMES[r] : "전체"}
        </Link>
      ))}
    </nav>
  );
}

export function LiveReviewView({ items, stats: initialStats, role }: { items: ReviewItem[]; stats: ReviewStats; role?: RoleId }) {
  const router = useRouter();
  const [index, setIndex] = React.useState(0);
  const [answerShown, setAnswerShown] = React.useState(false);
  const [results, setResults] = React.useState<Record<string, ReviewResult>>({});
  const [graded, setGraded] = React.useState<Record<string, McqGradeResult>>({});
  const [pendingId, setPendingId] = React.useState<string | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [refreshing, startRefresh] = React.useTransition();
  // 현황은 평가 응답에 실려 오는 서버 값으로 바꾼다. 서버가 다시 세지 못한 평가(unsynced)만 화면에서 빼고 더한다.
  // "오늘 나중에 다시"는 학습 단계 시각을 서버만 알아 추정하지 않는다 (다음 동기화 때 맞춰진다).
  const [stats, setStats] = React.useState(initialStats);
  const [unsynced, setUnsynced] = React.useState<string[]>([]);
  // router.refresh() 로 서버가 새 stats prop 을 주면(큐가 같아 key 가 그대로여도) 그 값으로 다시 맞춘다.
  // effect 대신 렌더 중에 이전 prop 과 비교한다 (React 권장 패턴, 한 번 더 그리지 않는다).
  const [prevInitial, setPrevInitial] = React.useState(initialStats);
  if (prevInitial !== initialStats) {
    setPrevInitial(initialStats);
    setStats(initialStats);
    setUnsynced([]);
  }

  const rated = Object.values(results);
  const unsyncedNew = items.filter((i) => i.state === "new" && unsynced.includes(i.card.id)).length;
  const unsyncedDue = unsynced.length - unsyncedNew;
  const pos = Math.min(index, items.length - 1);
  const allDone = items.length > 0 && rated.length === items.length;

  const go = (i: number) => {
    setIndex(i);
    setAnswerShown(false);
    setError(null);
  };

  const rate = async (card: CardView, r: FsrsRating) => {
    if (pendingId || results[card.id]) return; // 한 카드는 한 번만. 중복 클릭이 두 번 저장되지 않게
    setPendingId(card.id);
    setError(null);
    try {
      const res = await submitReview(card.id, r);
      if (res.ok) {
        setResults((p) => ({ ...p, [card.id]: res.result }));
        if (res.stats) {
          setStats(res.stats);
          setUnsynced([]);
        } else {
          setUnsynced((p) => [...p, card.id]);
        }
      } else {
        setError(res.message);
      }
    } catch {
      setError("평가를 저장하지 못했습니다. 잠시 후 다시 시도하세요.");
    } finally {
      setPendingId(null);
    }
  };

  const current = items[pos];
  const result = current ? results[current.card.id] : undefined;
  const g = current ? graded[current.card.id] : undefined;

  return (
    <div className="space-y-6" data-testid="review-live">
      <Header subtitle="떠올려 본 뒤 정답을 펼치고 FSRS 1–4 로 자가 평가합니다. 평가는 바로 저장됩니다." />
      <RoleScope role={role} />

      <section aria-label="오늘 복습 현황" data-testid="review-stats" className="rounded-xl border border-slate-200 bg-white p-4">
        <dl className="grid grid-cols-2 gap-3 text-center sm:grid-cols-4">
          <Stat label="오늘 평가" value={stats.reviewedToday + unsynced.length} testId="review-reviewed-today" />
          <Stat label="지금 복습할 카드" value={Math.max(0, stats.dueNow - unsyncedDue)} testId="review-due-now" />
          <Stat label="남은 새 카드" value={Math.max(0, stats.newAvailable - unsyncedNew)} testId="review-new-left" />
          <Stat label="오늘 나중에 다시" value={stats.laterToday} testId="review-later-today" />
        </dl>
        <p className="mt-2 text-center text-xs text-slate-500">
          {stats.day} 기준 (UTC{stats.utcOffset}) · 새 카드 하루 {stats.newLimit}개{role ? " · 현황 수치는 전체 카드 기준" : ""}
        </p>
      </section>

      {items.length === 0 || allDone ? (
        <EmptyState>
          {allDone && (
            <p data-testid="review-done" className="font-semibold text-emerald-800">
              불러온 카드 {items.length}개를 모두 평가했습니다.
            </p>
          )}
          <Button type="button" variant="outline" size="sm" disabled={refreshing} onClick={() => startRefresh(() => router.refresh())}>
            {refreshing ? "불러오는 중…" : "큐 다시 불러오기"}
          </Button>
        </EmptyState>
      ) : (
        <>
          <CardNav done={items.map((i) => Boolean(results[i.card.id]))} position={pos} onSelect={go} />
          <ReviewCard
            item={current}
            position={pos}
            total={items.length}
            answerShown={answerShown}
            onToggleAnswer={() => setAnswerShown((v) => !v)}
            onMcqGraded={(r) => setGraded((p) => (p[r.questionId] ? p : { ...p, [r.questionId]: r }))}
            mcqGraded={g}
          >
            <SelfRating
              disabled={(current.card.type === "mcq" ? !g : !answerShown) || pendingId !== null || Boolean(result)}
              allowed={g && !g.correct ? [1] : undefined}
              note={g && !g.correct ? "오답이라 평점은 1 · Again 으로 고정됩니다." : undefined}
              value={result ? result.rating : null}
              onRate={(r) => void rate(current.card, r)}
              recordedMessage={
                result ? (
                  <>
                    {" "}
                    로 저장했습니다. 다음 복습: <strong data-testid="review-next-due">{formatDueAt(result.nextDue, stats.utcOffset)}</strong> (
                    {result.scheduledDays > 0 ? `${result.scheduledDays}일 뒤` : "오늘 다시"}, {STATE_LABEL[result.state]})
                  </>
                ) : undefined
              }
            />
            {pendingId === current.card.id && (
              <p role="status" className="text-xs text-slate-500">
                저장 중…
              </p>
            )}
            {error && (
              <p role="alert" data-testid="review-error" className="text-xs font-semibold text-rose-700">
                {error}
              </p>
            )}
            {result && pos < items.length - 1 && (
              <div className="flex justify-end">
                <Button type="button" variant="primary" size="sm" onClick={() => go(pos + 1)}>
                  다음 복습 카드 →
                </Button>
              </div>
            )}
          </ReviewCard>
        </>
      )}
    </div>
  );
}

function Stat({ label, value, testId }: { label: string; value: number; testId: string }) {
  return (
    <div>
      <dt className="text-xs text-slate-500">{label}</dt>
      <dd className="text-lg font-bold text-slate-900" data-testid={testId}>
        {value}
      </dd>
    </div>
  );
}

function CardNav({ done, position, onSelect }: { done: boolean[]; position: number; onSelect: (i: number) => void }) {
  return (
    <nav aria-label="복습 카드" className="flex flex-wrap gap-1.5">
      {done.map((d, i) => (
        <button
          key={i}
          type="button"
          aria-current={i === position ? "true" : undefined}
          onClick={() => onSelect(i)}
          className={`cursor-pointer rounded-lg border px-3 py-1.5 text-xs font-semibold ${
            i === position
              ? "border-indigo-600 bg-indigo-600 text-white"
              : d
                ? "border-emerald-300 bg-emerald-50 text-emerald-900"
                : "border-slate-200 bg-white text-slate-700"
          }`}
        >
          카드 #{i + 1} {d ? "✓" : ""}
        </button>
      ))}
    </nav>
  );
}

function ReviewCard(props: {
  item: ReviewItem;
  position: number;
  total: number;
  answerShown: boolean;
  onToggleAnswer: () => void;
  onMcqGraded: (r: McqGradeResult) => void;
  /** 이 카드의 첫 채점 결과. 상위에 보존해 다시 열어도 재제출되지 않는다 (AG 리뷰 #24 HIGH). */
  mcqGraded?: McqGradeResult;
  children: React.ReactNode;
}) {
  const { card } = props.item;
  const answer = card.type === "concept" ? card.explanationMd : card.modelAnswerKo;
  return (
    <Card data-testid="review-card" data-card-id={card.id} data-card-state={props.item.state}>
      <CardHeader className="space-y-2">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-2">
            <Badge variant="default">
              복습 카드 {props.position + 1} / {props.total}
            </Badge>
            {props.item.state && <Badge variant="outline">{STATE_LABEL[props.item.state]}</Badge>}
            <Badge variant="outline">예정: {props.item.dueLabel}</Badge>
            <Badge variant="info">{props.item.topicName}</Badge>
            <Badge variant="secondary">{card.type === "concept" ? "개념 카드" : card.type === "mcq" ? "퀴즈 카드 · 객관식" : "퀴즈 카드"}</Badge>
            {card.status === "draft" && <Badge variant="warning">검수 전 (draft)</Badge>}
          </div>
          <Link href={`/questions/${card.id}`} className={buttonVariants({ variant: "outline", size: "sm" })}>
            문항 화면 열기 →
          </Link>
        </div>
        <Markdown className="text-base text-slate-900">{card.promptMd}</Markdown>
      </CardHeader>
      <CardContent className="space-y-5">
        <AttributionBadge attribution={card.attribution} />
        {card.type === "mcq" ? (
          <McqSolve key={card.id} card={card} onGraded={props.onMcqGraded} graded={props.mcqGraded} />
        ) : (
          <div className="space-y-3 rounded-xl border border-slate-200 bg-slate-50 p-4">
            <Button type="button" variant="outline" size="sm" onClick={props.onToggleAnswer} data-testid="toggle-answer-btn" aria-expanded={props.answerShown}>
              {props.answerShown ? "정답 가리기" : "정답 확인하기"}
            </Button>
            {props.answerShown ? (
              <div data-testid="review-answer">
                {answer ? <Markdown>{answer}</Markdown> : <p className="text-xs text-slate-500">등록된 정답이 없습니다.</p>}
              </div>
            ) : (
              <p className="text-xs text-slate-500">먼저 스스로 떠올린 뒤 정답을 확인하세요. 정답을 본 뒤에 평점을 고를 수 있습니다.</p>
            )}
          </div>
        )}
        {props.children}
      </CardContent>
    </Card>
  );
}
