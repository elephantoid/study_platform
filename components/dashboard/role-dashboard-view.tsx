"use client";

import * as React from "react";
import Link from "next/link";
import type { Dashboard } from "@/lib/content/types";
import { ROLE_IDS, ROLE_NAMES } from "@/lib/content/types";
import { formatTimestamp } from "@/lib/format";
import { AttributionBadge } from "@/components/common/attribution-badge";
import { AuthGateBanner } from "@/components/common/auth-gate-banner";
import { ReviewSavedNotice } from "@/components/common/review-saved-notice";
import { useDemoSession } from "@/components/layout/demo-session";
import { Badge } from "@/components/ui/badge";
import { buttonVariants } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";

const WEIGHT_LABEL: Record<number, string> = { 3: "핵심", 2: "중요", 1: "참고" };

type Topic = Dashboard["topics"][number];

/** 가중치별로 묶는다(3 → 1). 카드마다 같은 가중치 배지를 반복하는 대신 묶음 제목이 가중치를 말한다. 묶음 안 순서는 로더 순서를 지킨다. */
function groupByWeight(topics: Topic[]): { weight: number; topics: Topic[] }[] {
  const weights = [...new Set(topics.map((t) => t.weight))].sort((a, b) => b - a);
  return weights.map((weight) => ({ weight, topics: topics.filter((t) => t.weight === weight) }));
}

// 직무 탭: 활성 탭은 색 말고도 굵기·테두리 두께로 구분한다(색 단독 신호 금지). 터치 대상 44px 이상.
const ROLE_TAB =
  "flex min-h-11 items-center rounded-xl border px-3 py-2 text-sm break-keep focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 focus-visible:ring-offset-2";

// 보이는 버튼(32·40px)은 그대로 두고 클릭 영역만 세로 44px 로 넓힌다(better-accessibility hit-areas: 의사 요소 확장).
// 넓힌 영역끼리 겹치지 않게, 이 버튼들이 줄바꿈되는 묶음은 행 간격을 12px(gap-y-3) 이상 둔다.
const HIT_44 = "relative after:absolute after:inset-x-0 after:top-1/2 after:h-11 after:-translate-y-1/2";

/** reviewLive(API 모드): 복습이 로그인 없이 저장되므로 열람 전용 배너 대신 저장 안내를 보여 준다. */
export function RoleDashboardView({ dashboard, demoDueCount, reviewLive }: { dashboard: Dashboard; demoDueCount: number; reviewLive: boolean }) {
  const { isLoggedIn } = useDemoSession();
  const dueCount = isLoggedIn ? demoDueCount : dashboard.dueCount;

  return (
    <div className="space-y-8">
      <section className="space-y-4">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
          <div className="space-y-1">
            <h1 className="text-2xl font-bold tracking-tight text-balance break-keep text-slate-900">{dashboard.role.name} 학습 대시보드</h1>
            <p className="text-sm text-pretty break-keep text-slate-600">직무 가중치가 높은 토픽부터 개념 카드와 퀴즈 카드를 공부합니다.</p>
          </div>
          {/* 이 화면의 주 행동은 아래 "복습 큐 열기" 하나다. 나머지 이동은 보조 버튼으로 둔다. */}
          <div className="flex flex-wrap gap-x-2 gap-y-3">
            <Link href={`/questions?type=quiz&role=${dashboard.role.id}`} className={`${buttonVariants({ variant: "outline", size: "sm" })} ${HIT_44}`}>
              퀴즈 카드 풀기
            </Link>
            <Link href="/lectures" className={`${buttonVariants({ variant: "outline", size: "sm" })} ${HIT_44}`}>
              강의 보기
            </Link>
          </div>
        </div>

        <nav aria-label="직무 선택" className="grid grid-cols-2 gap-2 sm:grid-cols-4">
          {ROLE_IDS.map((id) => {
            const active = id === dashboard.role.id;
            return (
              <Link
                key={id}
                href={`/roles/${id}`}
                aria-current={active ? "page" : undefined}
                className={`${ROLE_TAB} ${
                  active
                    ? "border-indigo-600 bg-indigo-50 font-bold text-indigo-950 ring-1 ring-inset ring-indigo-600"
                    : "border-slate-200 bg-white font-medium text-slate-700 hover:border-slate-300 hover:bg-slate-50 hover:text-slate-900"
                }`}
              >
                {ROLE_NAMES[id]}
              </Link>
            );
          })}
        </nav>
      </section>

      {reviewLive ? <ReviewSavedNotice /> : !isLoggedIn && <AuthGateBanner actionLabel="FSRS 복습 기록과 숙련도 집계" />}

      <Card>
        <CardContent className="flex flex-col justify-between gap-4 p-5 sm:flex-row sm:items-center">
          <h2 className="flex flex-col gap-1">
            <span className="text-sm font-medium text-slate-600">오늘 복습할 카드</span>
            <span className="text-3xl font-bold tracking-tight tabular-nums text-slate-900" data-testid="dashboard-due-count">
              {dueCount}개
            </span>
          </h2>
          <Link href={`/review?role=${dashboard.role.id}`} className={`${buttonVariants({ variant: "primary", size: "default" })} ${HIT_44}`}>
            복습 큐 열기
          </Link>
        </CardContent>
      </Card>

      <section className="space-y-5" aria-labelledby="role-topics-title">
        <div className="space-y-1">
          <h2 id="role-topics-title" className="text-lg font-bold text-slate-900">
            직무 토픽
          </h2>
          <p className="text-sm text-pretty break-keep text-slate-600">가중치(1–3)가 높은 묶음부터 보여 줍니다.</p>
        </div>
        {groupByWeight(dashboard.topics).map((group) => (
          <div key={group.weight} className="space-y-3">
            <h3 className="flex items-baseline gap-2 text-sm font-semibold text-slate-800">
              {WEIGHT_LABEL[group.weight] ?? "기타"}
              <span className="font-normal text-slate-600">가중치 {group.weight}</span>
            </h3>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              {group.topics.map((t) => (
                <Card key={t.id} data-testid={`topic-card-${t.id}`} className="flex flex-col gap-4 p-5">
                  <h4 className="text-base leading-snug font-semibold text-balance break-keep text-slate-900">{t.name}</h4>
                  {/* 카드 수는 행동 버튼에 붙인다. 0개인 종류는 버튼과 함께 숨긴다. */}
                  <div className="flex flex-wrap gap-x-2 gap-y-3">
                    {t.cardCounts.concept > 0 && (
                      <Link href={`/questions?topic=${t.id}&type=concept`} className={`${buttonVariants({ variant: "outline", size: "sm" })} ${HIT_44}`}>
                        개념 카드 <span className="tabular-nums text-slate-500">{t.cardCounts.concept}</span>
                      </Link>
                    )}
                    {t.cardCounts.quiz > 0 && (
                      <Link href={`/questions?topic=${t.id}&type=quiz`} className={`${buttonVariants({ variant: "outline", size: "sm" })} ${HIT_44}`}>
                        퀴즈 카드 <span className="tabular-nums text-slate-500">{t.cardCounts.quiz}</span>
                      </Link>
                    )}
                  </div>
                  {/* 토픽 카드는 본문을 그리지 않는다. 이 토픽 카드들의 실제 출처를 모두 적는다. */}
                  <div className="mt-auto flex flex-wrap gap-1 border-t border-slate-100 pt-3">
                    {t.sources.map((s) => (
                      <AttributionBadge key={s.sourceId} attribution={s} compact />
                    ))}
                  </div>
                </Card>
              ))}
            </div>
          </div>
        ))}
      </section>

      <section className="space-y-3" aria-labelledby="role-lectures-title">
        <h2 id="role-lectures-title" className="text-lg font-bold text-slate-900">
          연결된 강의
        </h2>
        {dashboard.lectures.map((lec) => (
          <Card key={lec.id}>
            <CardContent className="space-y-3 p-5">
              <div className="flex flex-wrap items-center gap-2">
                <Badge variant="default">{lec.course}</Badge>
                <Badge variant="outline">{lec.term}</Badge>
                <Badge variant="info" className="tabular-nums">
                  재생시간 {formatTimestamp(lec.durationSec)}
                </Badge>
                {lec.status === "draft" && <Badge variant="warning">검수 대기 (draft) — 영상 및 챕터 이동 제공</Badge>}
              </div>
              <Link
                href={`/lectures/${lec.id}`}
                className="block rounded-sm text-base font-bold text-pretty break-words text-slate-900 hover:text-indigo-700 hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 focus-visible:ring-offset-2"
              >
                {lec.title}
              </Link>
              <AttributionBadge attribution={lec.attribution} />
            </CardContent>
          </Card>
        ))}
      </section>
    </div>
  );
}
