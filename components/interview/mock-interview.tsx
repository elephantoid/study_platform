"use client";

import * as React from "react";
import {
  finishMock,
  revealMock,
  scoreMock,
  startMock,
  type MockQuestion,
  type MockReveal,
} from "@/app/interview/actions";
import type { FsrsRating, MockFinish, Readiness } from "@/lib/content/types";
import { elapsedSec, formatClock, remainingMs } from "@/lib/interview/timer";
import { Markdown, safeUrl } from "@/components/common/markdown";
import { ReadinessPanel } from "@/components/interview/readiness-panel";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Textarea } from "@/components/ui/textarea";

const COUNTS = [3, 5, 10] as const;

const SCORES: { score: FsrsRating; label: string }[] = [
  { score: 1, label: "1 · 답하지 못함" },
  { score: 2, label: "2 · 일부만" },
  { score: 3, label: "3 · 합격선" },
  { score: 4, label: "4 · 막힘 없이" },
];

type Session = { sessionId: number; domain: string; questions: MockQuestion[] };
type Phase =
  | { kind: "pick" }
  | { kind: "question"; index: number; startedAt: number }
  | { kind: "revealed"; index: number; elapsed: number; reveal: MockReveal | null; failed: boolean; scored: FsrsRating | null }
  | { kind: "done"; finish: MockFinish };

/**
 * 모의면접 (docs/INTERVIEW_RESEARCH.md §3.3). 영역 선택 → 문항과 타이머 → 공개 → 자가평가 1–4 → 다음 → 끝내기.
 * 답 메모는 이 브라우저에만 있고 서버로 보내지 않는다. 시간이 끝나면 답을 자동으로 공개한다.
 * 점수는 서버가 모의면접 기록과 FSRS 평점으로 함께 저장한다(오너 결정 7).
 */
export function MockInterview({ initialReadiness }: { initialReadiness: Readiness }) {
  const [readiness, setReadiness] = React.useState(initialReadiness);
  const [domain, setDomain] = React.useState(() => initialReadiness.domains.find((d) => d.poolCards > 0)?.id ?? "");
  const [count, setCount] = React.useState<number>(5);
  const [session, setSession] = React.useState<Session | null>(null);
  const [phase, setPhase] = React.useState<Phase>({ kind: "pick" });
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [memo, setMemo] = React.useState("");
  const [now, setNow] = React.useState(0);
  const [scoredCount, setScoredCount] = React.useState(0);
  const [stale, setStale] = React.useState(false);
  /** 자동 공개(타이머)와 버튼이 같은 문항을 두 번 공개하지 않게 하는 동기 가드. 값 = "세션:문항". */
  const revealedKey = React.useRef<string | null>(null);
  const answerHeading = React.useRef<HTMLHeadingElement>(null);

  const current = session && (phase.kind === "question" || phase.kind === "revealed") ? session.questions[phase.index] : null;

  /** 답을 받아 그 문항이 아직 화면에 있을 때만 넣는다. 실패하면 다시 시도할 수 있게 표시한다. */
  const loadReveal = React.useCallback(
    async (index: number) => {
      if (!session) return;
      setPhase((p) => (p.kind === "revealed" && p.index === index ? { ...p, failed: false } : p));
      let reveal: MockReveal | null = null;
      try {
        const res = await revealMock(session.questions[index].questionId);
        if (res.ok) reveal = res.reveal;
        else setError(res.message);
      } catch (e) {
        console.error(e);
        setError("답을 불러오지 못했습니다. 다시 시도하세요.");
      }
      setPhase((p) => (p.kind === "revealed" && p.index === index ? { ...p, reveal, failed: reveal === null } : p));
    },
    [session]
  );

  const reveal = React.useCallback(
    (index: number, startedAt: number) => {
      if (!session) return;
      const key = `${session.sessionId}:${index}`;
      if (revealedKey.current === key) return;
      revealedKey.current = key;
      setPhase({ kind: "revealed", index, elapsed: elapsedSec(startedAt, Date.now()), reveal: null, failed: false, scored: null });
      void loadReveal(index);
    },
    [session, loadReveal]
  );

  // 답이 들어오면 공개 영역 제목으로 초점을 옮긴다 (눌렀던 '답 공개' 버튼은 사라진다).
  const loaded = phase.kind === "revealed" && phase.reveal !== null;
  React.useEffect(() => {
    if (loaded) answerHeading.current?.focus();
  }, [loaded]);

  // 문항 타이머: 1초마다 다시 그리고, 시간이 끝나면 한 번만 자동 공개한다.
  const revealRef = React.useRef(reveal);
  React.useEffect(() => {
    revealRef.current = reveal;
  }, [reveal]);
  React.useEffect(() => {
    if (phase.kind !== "question" || !current) return;
    const { index, startedAt } = phase;
    const limit = current.suggestedSec;
    const tick = () => {
      const n = Date.now();
      setNow(n);
      if (remainingMs(startedAt, limit, n) === 0) {
        window.clearInterval(t);
        revealRef.current(index, startedAt);
      }
    };
    const t = window.setInterval(tick, 1000);
    tick();
    return () => window.clearInterval(t);
  }, [phase, current]);

  /** Server Action 이 던져도(네트워크) busy 가 풀리고 오류가 보이게 한다. */
  async function run(f: () => Promise<void>) {
    setBusy(true);
    setError(null);
    try {
      await f();
    } catch (e) {
      console.error(e);
      setError("요청을 보내지 못했습니다. 잠시 후 다시 시도하세요.");
    } finally {
      setBusy(false);
    }
  }

  const start = () =>
    run(async () => {
      const res = await startMock(domain, count);
      if (!res.ok) return setError(res.message);
      if (res.questions.length === 0) return setError("출제할 문항이 없습니다.");
      setSession({ sessionId: res.sessionId, domain: res.domain, questions: res.questions });
      setScoredCount(0);
      setStale(false);
      setMemo("");
      revealedKey.current = null;
      setPhase({ kind: "question", index: 0, startedAt: Date.now() });
    });

  const score = (s: FsrsRating) =>
    run(async () => {
      if (!session || phase.kind !== "revealed" || phase.scored !== null) return;
      const res = await scoreMock(session.sessionId, session.questions[phase.index].questionId, s, phase.elapsed);
      // 앞선 요청이 저장됐는데 응답만 잃었으면 서버는 이미 점수를 갖고 있다: 저장된 것으로 보고 진행한다.
      if (!res.ok && res.code !== "MOCK_ALREADY_ANSWERED") return setError(res.message);
      if (!res.ok) setError(res.message);
      setScoredCount((n) => n + 1);
      setPhase({ ...phase, scored: s });
    });

  function next() {
    if (!session || phase.kind !== "revealed") return;
    setMemo("");
    setPhase({ kind: "question", index: phase.index + 1, startedAt: Date.now() });
    window.scrollTo({ top: 0 });
  }

  const finish = () =>
    run(async () => {
      if (!session) return;
      const res = await finishMock(session.sessionId);
      if (!res.ok && res.code === "MOCK_SESSION_FINISHED") {
        // 앞선 요청이 끝냈는데 응답만 잃었다: 결과 요약은 없지만 기록은 남았다.
        restart();
        setStale(true);
        return setError("이 세션은 이미 끝났습니다. 준비도는 새로고침하면 반영됩니다.");
      }
      if (!res.ok) return setError(res.message);
      if (res.readiness) setReadiness(res.readiness);
      setStale(res.readiness === null);
      setPhase({ kind: "done", finish: res.finish });
    });

  function restart() {
    setSession(null);
    revealedKey.current = null;
    setPhase({ kind: "pick" });
    setError(null);
  }

  const total = session?.questions.length ?? 0;
  const domainName = (id: string) => readiness.domains.find((d) => d.id === id)?.name ?? id;

  return (
    <div className="space-y-4" data-testid="mock-interview">
      {error && (
        <p role="alert" data-testid="mock-error" className="rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-sm text-rose-800">
          {error}
        </p>
      )}

      {phase.kind === "pick" && (
        <>
          <Card>
            <CardHeader>
              <CardTitle className="text-base">영역과 문항 수</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <fieldset className="space-y-2">
                <legend className="text-xs font-semibold text-slate-700">영역</legend>
                <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
                  {readiness.domains.map((d) => (
                    <Button
                      key={d.id}
                      type="button"
                      variant={domain === d.id ? "primary" : "outline"}
                      aria-pressed={domain === d.id}
                      disabled={d.poolCards === 0}
                      onClick={() => setDomain(d.id)}
                      data-testid={`mock-domain-${d.id}`}
                      className="h-auto flex-col items-start py-2 text-left"
                    >
                      <span>{d.name}</span>
                      <span className="text-[11px] opacity-80">{d.poolCards === 0 ? "카드 준비 중" : `${d.poolCards}장`}</span>
                    </Button>
                  ))}
                </div>
              </fieldset>
              <fieldset className="space-y-2">
                <legend className="text-xs font-semibold text-slate-700">문항 수</legend>
                <div className="flex gap-2">
                  {COUNTS.map((c) => (
                    <Button key={c} type="button" size="sm" variant={count === c ? "primary" : "outline"} aria-pressed={count === c} onClick={() => setCount(c)}>
                      {c}문항
                    </Button>
                  ))}
                </div>
              </fieldset>
              <Button type="button" variant="primary" disabled={busy || !domain} onClick={start} data-testid="mock-start">
                {busy ? "준비 중…" : "모의면접 시작"}
              </Button>
              {!domain && (
                <p className="text-xs text-slate-600" data-testid="mock-pool-empty">
                  아직 출제할 면접 카드가 없습니다. 콘텐츠가 들어오면 영역을 고를 수 있습니다.
                </p>
              )}
            </CardContent>
          </Card>
          <ReadinessPanel readiness={readiness} />
        </>
      )}

      {current && session && (phase.kind === "question" || phase.kind === "revealed") && (
        <Card data-testid="mock-question">
          <CardHeader className="flex flex-row flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <Badge variant="info">{domainName(session.domain)}</Badge>
              <Badge variant="outline">{current.topicName}</Badge>
              <span className="text-xs text-slate-500" data-testid="mock-progress">
                {phase.index + 1} / {total}
              </span>
            </div>
            {phase.kind === "question" ? (
              <span className="font-mono text-lg tabular-nums text-slate-900" data-testid="mock-timer" aria-live="off">
                {formatClock(remainingMs(phase.startedAt, current.suggestedSec, now || phase.startedAt))}
              </span>
            ) : (
              <span className="text-xs text-slate-600" data-testid="mock-elapsed">
                {formatClock(phase.elapsed * 1000)} 사용
              </span>
            )}
          </CardHeader>
          <CardContent className="space-y-4">
            <Markdown>{current.promptMd}</Markdown>
            <div className="space-y-1">
              <label htmlFor="mock-memo" className="text-xs font-semibold text-slate-700">
                답 메모 (이 브라우저에만 남고 서버로 보내지 않습니다)
              </label>
              <Textarea id="mock-memo" value={memo} onChange={(e) => setMemo(e.target.value)} disabled={phase.kind !== "question"} />
            </div>
            {phase.kind === "question" && (
              <div className="flex flex-wrap items-center gap-3">
                <Button type="button" variant="primary" onClick={() => reveal(phase.index, phase.startedAt)} data-testid="mock-reveal">
                  답 공개
                </Button>
                {current.type === "open" && (
                  // 새 탭: 이 세션의 타이머·메모를 잃지 않는다. 점수는 여기서 자가평가로 매긴다 (AI 점수는 참고용).
                  <a
                    href={`/interview/ai/${current.questionId}?mock=${session.sessionId}`}
                    target="_blank"
                    rel="noopener"
                    className="text-sm text-indigo-700 underline underline-offset-2"
                    data-testid="mock-ai-link"
                  >
                    AI 면접관으로 연습 ↗
                  </a>
                )}
              </div>
            )}
            {phase.kind === "revealed" && (
              <>
                <h2 ref={answerHeading} tabIndex={-1} className="text-sm font-semibold text-slate-900 outline-none">
                  답
                </h2>
                {phase.reveal ? (
                  <RevealView reveal={phase.reveal} />
                ) : phase.failed ? (
                  <Button type="button" variant="outline" size="sm" onClick={() => void loadReveal(phase.index)} data-testid="mock-reveal-retry">
                    답 다시 불러오기
                  </Button>
                ) : (
                  <p className="text-sm text-slate-600">답을 불러오는 중…</p>
                )}
                <div className="space-y-2" data-testid="mock-score">
                  <p className="text-xs font-semibold text-slate-700">면접 답으로 몇 점인가요? (같은 점수가 FSRS 복습 평점으로도 저장됩니다)</p>
                  <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    {SCORES.map((s) => (
                      <Button
                        key={s.score}
                        type="button"
                        size="sm"
                        variant={phase.scored === s.score ? "primary" : "outline"}
                        className={phase.scored === s.score ? "disabled:opacity-100" : undefined}
                        aria-pressed={phase.scored === s.score}
                        disabled={busy || phase.scored !== null || !phase.reveal}
                        onClick={() => void score(s.score)}
                        data-testid={`mock-score-${s.score}`}
                      >
                        {phase.scored === s.score && <span aria-hidden="true">✓ </span>}
                        {s.label}
                      </Button>
                    ))}
                  </div>
                </div>
                <div className="flex flex-wrap gap-2">
                  {phase.index + 1 < total && (
                    <Button type="button" variant="secondary" disabled={busy || phase.scored === null} onClick={next} data-testid="mock-next">
                      다음 문항 →
                    </Button>
                  )}
                  <Button
                    type="button"
                    variant={phase.index + 1 < total ? "outline" : "primary"}
                    disabled={busy || (phase.scored === null && scoredCount === 0)}
                    onClick={() => void finish()}
                    data-testid="mock-finish"
                  >
                    세션 끝내기
                  </Button>
                </div>
              </>
            )}
          </CardContent>
        </Card>
      )}

      {phase.kind === "done" && (
        <>
          <Card data-testid="mock-summary">
            <CardHeader>
              <CardTitle className="text-base">세션 결과 — {domainName(phase.finish.domain)}</CardTitle>
            </CardHeader>
            <CardContent className="space-y-3 text-sm text-slate-700">
              <p>
                {phase.finish.answered}/{phase.finish.total}문항 · 평균 <strong data-testid="mock-summary-average">{phase.finish.averageScore.toFixed(2)}</strong>점 · 사용{" "}
                {formatClock(phase.finish.totalElapsedSec * 1000)}
              </p>
              {stale && (
                <p className="text-xs text-amber-800" data-testid="mock-readiness-stale">
                  준비도를 다시 불러오지 못했습니다. 아래 숫자는 세션 전 값이고, 새로고침하면 반영됩니다.
                </p>
              )}
              <Button type="button" variant="primary" onClick={restart} data-testid="mock-restart">
                새 세션
              </Button>
            </CardContent>
          </Card>
          <ReadinessPanel readiness={readiness} />
        </>
      )}
    </div>
  );
}

function RevealView({ reveal }: { reveal: MockReveal }) {
  return (
    <div className="space-y-4 rounded-lg border border-indigo-100 bg-indigo-50/40 p-4" data-testid="mock-answer">
      <section>
        <h3 className="text-xs font-semibold text-indigo-900">30초 핵심 답</h3>
        <p className="mt-1 text-sm text-slate-900" data-testid="mock-core-answer">
          {reveal.coreAnswerKo}
        </p>
      </section>
      {reveal.explanationMd && (
        <section>
          <h3 className="text-xs font-semibold text-indigo-900">깊은 답</h3>
          <Markdown className="mt-1">{reveal.explanationMd}</Markdown>
        </section>
      )}
      {reveal.modelAnswerKo && (
        <section>
          <h3 className="text-xs font-semibold text-indigo-900">모범답안</h3>
          <p className="mt-1 whitespace-pre-line text-sm text-slate-900">{reveal.modelAnswerKo}</p>
        </section>
      )}
      {reveal.rubric && (
        <section data-testid="mock-rubric">
          <h3 className="text-xs font-semibold text-indigo-900">채점 기준</h3>
          {reveal.rubric.mustHave.length > 0 && (
            <p className="mt-1 text-xs text-slate-700">반드시 포함: {reveal.rubric.mustHave.join(" · ")}</p>
          )}
          <ul className="mt-1 list-disc space-y-0.5 pl-5 text-sm text-slate-800">
            {reveal.rubric.criteria.map((c) => (
              <li key={c.id}>
                {c.desc} <span className="text-xs text-slate-500">({c.points}점)</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      <section>
        <h3 className="text-xs font-semibold text-indigo-900">함정</h3>
        <ul className="mt-1 list-disc space-y-0.5 pl-5 text-sm text-slate-800" data-testid="mock-pitfalls">
          {reveal.pitfalls.map((p) => (
            <li key={p}>{p}</li>
          ))}
        </ul>
      </section>
      {reveal.coding && (
        <section>
          <h3 className="text-xs font-semibold text-indigo-900">패턴: {reveal.coding.pattern}</h3>
          <ul className="mt-1 space-y-1 text-sm text-slate-800">
            {reveal.coding.problems.map((p) => (
              <li key={p.title}>
                {p.url && safeUrl(p.url) ? (
                  <a href={safeUrl(p.url)} target="_blank" rel="noopener noreferrer" className="text-indigo-700 underline">
                    {p.title}
                  </a>
                ) : (
                  <span>{p.title}</span>
                )}{" "}
                — {p.keyIdea} <span className="text-xs text-slate-500">(시간 {p.time}, 공간 {p.space})</span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {reveal.followUps && (
        <section>
          <h3 className="text-xs font-semibold text-indigo-900">꼬리질문</h3>
          <ol className="mt-1 list-decimal space-y-2 pl-5 text-sm text-slate-800">
            {reveal.followUps.map((f) => (
              <li key={f.id}>
                <Markdown>{f.promptMd}</Markdown>
                <details className="mt-1">
                  <summary className="cursor-pointer text-xs text-indigo-700">모범답안 보기</summary>
                  <p className="mt-1 whitespace-pre-line text-sm">{f.modelAnswerKo}</p>
                </details>
              </li>
            ))}
          </ol>
        </section>
      )}
      <section>
        <h3 className="text-xs font-semibold text-indigo-900">근거</h3>
        <ul className="mt-1 space-y-0.5 text-sm" data-testid="mock-references">
          {reveal.references.map((r) =>
            safeUrl(r.url) ? (
              <li key={r.url}>
                <a href={safeUrl(r.url)} target="_blank" rel="noopener noreferrer" className="text-indigo-700 underline">
                  {r.title}
                </a>
              </li>
            ) : null
          )}
        </ul>
      </section>
    </div>
  );
}
