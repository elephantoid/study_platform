"use client";

import * as React from "react";
import Link from "next/link";
import type { LectureSegmentView } from "@/lib/content/types";
import { isQuizType } from "@/lib/content/types";
import { formatTimestamp } from "@/lib/format";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

const CHARS_PER_MIN = 500; // 한국어 기술 글 읽기 속도 가정

function sectionChars(seg: LectureSegmentView): number {
  return (
    (seg.summaryKo?.length ?? 0) +
    (seg.readingParagraphs ?? []).reduce((n, p) => n + p.sentences.reduce((m, x) => m + x.textKo.length, 0), 0)
  );
}

function minutes(chars: number): number {
  return Math.max(1, Math.round(chars / CHARS_PER_MIN));
}

/**
 * 파이프라인 강의의 교재식 읽기 화면 (10–15분 분량).
 * 문장마다 근거 자막 구간이 있고, 시각을 누르면 영상이 그 구간으로 간다. 영상 플레이어는 부모가 소유한다.
 */
export function LectureReadingView({
  segments,
  videoCard,
  onSeek,
  onJumpSegment,
}: {
  segments: LectureSegmentView[];
  videoCard: React.ReactNode;
  onSeek: (sec: number) => void;
  onJumpSegment: (seg: LectureSegmentView) => void;
}) {
  const totalMin = minutes(segments.reduce((n, s) => n + sectionChars(s), 0));
  const [visibleId, setVisibleId] = React.useState(segments[0]?.id);
  const [citedKey, setCitedKey] = React.useState<string | null>(null);

  // 목차가 지금 읽는 절을 따라간다: 화면 위쪽 40% 안에 들어온 절 중 가장 위의 것.
  React.useEffect(() => {
    const nodes = segments.map((s) => document.getElementById(s.id)).filter((n): n is HTMLElement => !!n);
    if (nodes.length === 0 || typeof IntersectionObserver === "undefined") return;
    const io = new IntersectionObserver(
      (entries) => {
        const top = entries.filter((e) => e.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top)[0];
        if (top) setVisibleId(top.target.id);
      },
      { rootMargin: "-80px 0px -60% 0px" }, // 고정 헤더 아래부터 본다
    );
    nodes.forEach((n) => io.observe(n));
    return () => io.disconnect();
  }, [segments]);

  const toc = (
    <ol className="space-y-0.5 text-sm">
      {segments.map((seg, idx) => {
        const current = seg.id === visibleId;
        return (
          <li key={seg.id}>
            <a
              href={`#${seg.id}`}
              aria-current={current ? "location" : undefined}
              className={`flex items-baseline gap-2 rounded-md px-2 py-1.5 hover:bg-slate-100 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500 ${
                current ? "bg-slate-100 font-semibold text-slate-900" : "text-slate-600"
              }`}
            >
              <span className="w-5 shrink-0 text-right tabular-nums text-slate-400">{idx + 1}</span>
              <span className="min-w-0 flex-1 truncate">{seg.title}</span>
            </a>
          </li>
        );
      })}
    </ol>
  );

  return (
    <div className="grid grid-cols-1 gap-6 lg:grid-cols-12" data-testid="lecture-reading-view">
      <aside className="order-first lg:order-last lg:col-span-5">
        {/* 데스크톱에서만 영상·목차를 고정한다(top-20 = 고정 앱 헤더 아래). 모바일에서 고정하면 영상 카드가 본문을 가린다. */}
        <div className="space-y-3 lg:sticky lg:top-20">
          {videoCard}
          <Card className="hidden lg:block">
            <CardHeader className="pb-2">
              <CardTitle className="text-sm">목차 · 약 {totalMin}분 읽기</CardTitle>
            </CardHeader>
            <CardContent className="max-h-[calc(100vh-30rem)] min-h-32 overflow-y-auto pt-0">
              <nav aria-label="강의 목차">{toc}</nav>
            </CardContent>
          </Card>
        </div>
      </aside>

      <article className="min-w-0 rounded-xl border border-slate-200 bg-white px-5 py-6 sm:px-8 sm:py-8 lg:col-span-7">
        <header className="space-y-3 border-b border-slate-100 pb-6">
          <p className="text-sm font-medium text-slate-500">강의 읽기 자료 · 약 {totalMin}분</p>
          <p className="text-sm leading-6 text-slate-600" data-testid="pipeline-provenance-note">
            문장마다 강의 자막 구간을 인용했고, 서로 다른 계열 판정자 두 명이 모두 자막이 뒷받침한다고 본 문장만 남겼습니다. 문장 끝
            시각을 누르면 그 근거 구간으로 영상이 이동합니다.
          </p>
          <details className="rounded-md border border-slate-200 lg:hidden">
            <summary className="cursor-pointer rounded-md px-3 py-2 text-sm font-medium text-slate-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500">목차 ({segments.length}절)</summary>
            <nav aria-label="강의 목차" className="px-1 pb-2">
              {toc}
            </nav>
          </details>
        </header>

        <div className="space-y-12 pt-8">
          {segments.map((seg, idx) => (
            <section
              key={seg.id}
              id={seg.id}
              aria-labelledby={`${seg.id}-h`}
              data-testid={`reading-section-${seg.id}`}
              className="scroll-mt-20 space-y-4"
            >
              <div className="space-y-1">
                <h2 id={`${seg.id}-h`} className="text-xl font-bold leading-snug tracking-tight text-slate-900">
                  <span className="mr-2 tabular-nums text-slate-400">{idx + 1}</span>
                  {seg.title}
                </h2>
                <p className="flex flex-wrap items-center gap-x-3 text-xs text-slate-500">
                  <button
                    type="button"
                    onClick={() => onJumpSegment(seg)}
                    className="cursor-pointer rounded font-medium text-slate-600 underline-offset-2 hover:text-indigo-700 hover:underline focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500"
                  >
                    <span aria-hidden="true">▶</span> 영상 {formatTimestamp(seg.startSec)}–{formatTimestamp(seg.endSec)}
                  </button>
                </p>
              </div>

              {seg.summaryKo && (
                <p className="border-l-2 border-slate-300 pl-4 text-base leading-7 text-slate-600" data-testid={`segment-summary-${seg.id}`}>
                  {seg.summaryKo}
                </p>
              )}

              {(seg.readingParagraphs ?? []).map((p, pi) => (
                <p key={pi} className="text-base leading-8 text-slate-800">
                  {p.sentences.map((x, si) => {
                    const key = `${seg.id}-${pi}-${si}`;
                    const from = Math.floor(x.fromSec);
                    return (
                      <React.Fragment key={si}>
                        <span className={citedKey === key ? "rounded bg-amber-100/80 transition-colors" : "transition-colors"}>{x.textKo}</span>
                        <button
                          type="button"
                          onClick={() => {
                            setCitedKey(key);
                            onSeek(from);
                          }}
                          data-testid={`evidence-${seg.id}-${pi + 1}-${si + 1}`}
                          aria-label={`근거 구간 ${formatTimestamp(from)}–${formatTimestamp(Math.ceil(x.toSec))}로 영상 이동`}
                          className="mx-0.5 inline-block cursor-pointer rounded px-1 py-0.5 align-super text-[11px] font-medium leading-none tabular-nums text-slate-500 hover:bg-indigo-50 hover:text-indigo-700 focus-visible:bg-indigo-50 focus-visible:text-indigo-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-500"
                        >
                          {formatTimestamp(from)}
                        </button>{" "}
                      </React.Fragment>
                    );
                  })}
                </p>
              ))}

              {seg.questions.length > 0 && (
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 rounded-md bg-slate-50 px-3 py-2">
                  <span className="text-xs font-medium text-slate-500">이 절로 연습하기</span>
                  {seg.questions.map((q) => (
                    <Link key={q.id} href={`/questions/${q.id}`} className="text-xs font-medium text-indigo-700 hover:underline">
                      {isQuizType(q.type) ? "퀴즈" : "개념"} · {q.id}
                    </Link>
                  ))}
                </div>
              )}
            </section>
          ))}
        </div>
      </article>
    </div>
  );
}
