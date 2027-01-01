"use client";

import * as React from "react";
import Link from "next/link";
import { answerAi, gradeAi, reloadAi, startAi, type AiFail } from "@/app/interview/ai/actions";
import type { AiAxis, AiBasis, AiScore, AiTurn, JudgeResult } from "@/lib/interview/ai-api";
import { Markdown } from "@/components/common/markdown";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Textarea } from "@/components/ui/textarea";
import { CodeInput, JudgeResultView, type CodingProblemRef } from "@/components/interview/code-input";
import { WhiteboardInput } from "@/components/interview/whiteboard-input";

const NOTICE_KEY = "study.ai-interviewer.notice.v1";
const MAX_ANSWER_BYTES = 8 * 1024;

/** 안내를 본 적이 있는지 (localStorage). 서버 렌더에서는 null: 안내·본문 둘 다 그리지 않는다. */
const noticeListeners = new Set<() => void>();
function readNotice(): boolean {
  try {
    return window.localStorage.getItem(NOTICE_KEY) === "1";
  } catch {
    return false;
  }
}
function subscribeNotice(f: () => void) {
  noticeListeners.add(f);
  return () => void noticeListeners.delete(f);
}

type Turn = { kind: "question"; target: string; text: string; fromModel: boolean } | { kind: "answer"; text: string };
type Session = { id: number; min: number; max: number };

/** Server Action 자체가 실패(연결 끊김·web 재시작)하면 응답이 없다: 저장됐는지 모른다. */
const LOST: AiFail = { ok: false, code: "LOST", message: "응답을 받지 못했습니다. 서버 기록을 확인합니다." };

function fromServer(t: AiTurn): Turn {
  return t.kind === "question" ? { kind: "question", target: t.target ?? "main", text: t.text, fromModel: t.fromModel ?? false } : { kind: "answer", text: t.text };
}

/** 질문 대상 → 화면 이름 (docs/API.md §8.3 `target`). */
export function targetLabel(target: string): string {
  if (target === "main") return "메인 질문";
  const [kind, rest] = [target.slice(0, target.indexOf(":")), target.slice(target.indexOf(":") + 1)];
  if (kind === "criterion") return `꼬리질문 · 기준 ${rest}`;
  if (kind === "pitfall") return "꼬리질문 · 함정 확인";
  if (kind === "followUp") return "꼬리질문 · 카드";
  return "꼬리질문";
}

/** 인용 근거의 카드 필드 경로 → 화면 이름. */
export function fieldLabel(field: string): string {
  const parts = field.split(".");
  if (parts[0] === "rubric") {
    if (parts[1] === "criteria") return `채점 기준 ${parts[2]}`;
    if (parts[1] === "modelAnswerKo") return "모범답안";
    if (parts[1] === "mustHave") return "필수 개념";
    if (parts[1] === "deductions") return "감점 항목";
  }
  if (parts[0] === "pitfalls") return "함정";
  if (parts[0] === "coreAnswerKo") return "핵심 답";
  if (parts[0] === "explanation") return "해설";
  if (parts[0] === "followUps") return parts.at(-1) === "promptMd" ? "꼬리질문" : "꼬리질문 모범답안";
  return field;
}

const VERDICT: Record<AiScore["verdict"], { label: string; variant: "success" | "warning" | "danger" }> = {
  pass: { label: "합격선", variant: "success" },
  partial: { label: "부분", variant: "warning" },
  fail: { label: "미달", variant: "danger" },
};

const AXES: { key: keyof AiScore["axes"]; label: string }[] = [
  { key: "accuracy", label: "정확성" },
  { key: "depth", label: "깊이" },
  { key: "tradeoff", label: "트레이드오프" },
  { key: "delivery", label: "전달" },
];

/**
 * AI 면접관 대화 (docs/AI_INTERVIEWER.md §5.3). 다음 질문은 서버 코드가 고르고, 모델은 판정만 한다.
 * 첫 실행 때 "로컬 모델 채점 — 참고용" 안내를 한 번 보인다 (이 브라우저의 localStorage).
 */
/** 첫 제출: 화이트보드(판독 글) 또는 손코딩(코드)과, 메인 질문에 바로 보낼 설명. */
type First = { drawing?: string | null; coding?: { problem: string; code: string }; explanation: string };

export function AiInterviewer({
  cardId,
  promptMd,
  mockSessionId,
  model,
  problems = [],
}: {
  cardId: string;
  promptMd: string;
  mockSessionId: number | null;
  model: string;
  /** 숨은 테스트가 있는 자작 코딩 문제 (판정기가 켜져 있을 때만). 있으면 "코드로 답하기" 가 생긴다. */
  problems?: CodingProblemRef[];
}) {
  const noticeSeen = React.useSyncExternalStore<boolean | null>(subscribeNotice, readNotice, () => null);
  const [session, setSession] = React.useState<Session | null>(null);
  const [turns, setTurns] = React.useState<Turn[]>([]);
  const [draft, setDraft] = React.useState("");
  const [busy, setBusy] = React.useState<null | "start" | "answer" | "grade">(null);
  const [error, setError] = React.useState<AiFail | null>(null);
  const [score, setScore] = React.useState<AiScore | null>(null);

  const [noticeDismissed, setNoticeDismissed] = React.useState(false);
  const startRef = React.useRef<HTMLButtonElement>(null);
  const scoreRef = React.useRef<HTMLHeadingElement>(null);
  const draftRef = React.useRef<HTMLTextAreaElement>(null);
  const [status, setStatus] = React.useState("");
  const [mode, setMode] = React.useState<"talk" | "whiteboard" | "code">("talk");
  const [drawing, setDrawing] = React.useState<string | null>(null);
  const [coding, setCoding] = React.useState<{ code: string; judge: JudgeResult } | null>(null);

  // 단계가 바뀌면 포커스를 다음 할 일로 옮긴다 (키보드·스크린리더).
  React.useEffect(() => {
    if (noticeDismissed) startRef.current?.focus();
  }, [noticeDismissed]);
  React.useEffect(() => {
    if (score) scoreRef.current?.focus();
  }, [score]);

  function acknowledge() {
    try {
      window.localStorage.setItem(NOTICE_KEY, "1");
    } catch {
      /* 저장 못 해도 이번에는 넘어간다 */
    }
    setNoticeDismissed(true);
    noticeListeners.forEach((f) => f());
  }

  const awaiting = turns.at(-1)?.kind === "question";
  const answeredFollowUps = Math.max(0, turns.filter((t) => t.kind === "answer").length - 1);
  const canGrade = session !== null && score === null && turns.some((t) => t.kind === "answer") && (!awaiting || answeredFollowUps >= session.min);
  const bytes = new TextEncoder().encode(draft.trim()).length;
  const answering = session !== null && awaiting && score === null;
  // 답을 보낸 뒤(성공·실패 모두) 입력란으로 돌아온다. 보내는 동안은 disabled 라 포커스를 잃는다.
  React.useEffect(() => {
    if (busy === null && answering) draftRef.current?.focus();
  }, [busy, answering]);

  /** 마지막 화이트보드·코드 제출. 모의 세션이 닫혀 "세션 없이 시작" 으로 다시 열 때 그대로 쓴다. */
  const lastFirst = React.useRef<First | undefined>(undefined);

  /** first: 화이트보드·손코딩의 첫 제출. 설명은 메인 질문의 첫 답으로 바로 보낸다. */
  async function start(mock: number | null = mockSessionId, first?: First) {
    lastFirst.current = first;
    setBusy("start");
    setError(null);
    let opened: Session | null = null;
    let question: Turn | null = null;
    try {
      const extra = first?.coding ? { coding: first.coding } : first?.drawing ? { drawing: first.drawing } : null;
      const r = await startAi(cardId, mock, extra).catch(() => LOST);
      if (!r.ok) return setError(r.code === "LOST" ? { ...r, message: "면접을 시작하지 못했습니다. 다시 시도하세요." } : r);
      opened = { id: r.session.sessionId, min: r.session.minFollowUps, max: r.session.maxFollowUps };
      question = { kind: "question", ...r.session.question };
      setSession(opened);
      setTurns([question]);
      setDrawing(first?.drawing ?? null);
      setCoding(first?.coding && r.session.judge ? { code: first.coding.code, judge: r.session.judge } : null);
      setStatus("메인 질문이 나왔습니다.");
    } finally {
      setBusy(null);
    }
    if (first && opened && question) {
      setDraft(first.explanation);
      await sendText(opened, [question], first.explanation);
    }
  }

  async function send() {
    if (!session || !draft.trim() || bytes > MAX_ANSWER_BYTES) return;
    await sendText(session, turns, draft.trim());
  }

  async function sendText(session: Session, turns: Turn[], text: string) {
    setBusy("answer");
    setError(null);
    setStatus("면접관이 답을 읽는 중입니다.");
    try {
      const r = await answerAi(session.id, text, turns.length).catch(() => LOST);
      if (r.ok) {
        setDraft("");
        setTurns((ts) => [...ts, { kind: "answer", text }, ...(r.answered.next ? [{ kind: "question" as const, ...r.answered.next }] : [])]);
        setStatus(r.answered.next ? "다음 질문이 나왔습니다." : "면접이 끝났습니다. 채점할 수 있습니다.");
        return;
      }
      setError(r);
      setStatus("");
      // 모델 실패면 서버는 아무것도 저장하지 않았다: 답을 입력란에 남긴다. 응답을 잃었거나 기록이 다르면
      // 서버 기록으로 다시 맞춘다 (이미 저장된 답은 입력란에서 지운다).
      if (r.code === "LOST" || r.code === "AI_SESSION_CHANGED") {
        const again = await reloadAi(session.id).catch(() => null);
        if (again?.ok) {
          const server = again.turns.map(fromServer);
          setTurns(server);
          const answers = server.filter((t) => t.kind === "answer");
          if (answers.at(-1)?.text === text) setDraft("");
        }
      }
    } finally {
      setBusy(null);
    }
  }

  async function grade() {
    if (!session) return;
    setBusy("grade");
    setError(null);
    setStatus("채점하는 중입니다. 몇 분 걸릴 수 있습니다.");
    try {
      const r = await gradeAi(session.id).catch(() => LOST);
      if (!r.ok) {
        setStatus("");
        return setError(r.code === "LOST" ? { ...r, message: "채점 응답을 받지 못했습니다. 다시 채점하면 저장된 결과가 있으면 그것을 보여 줍니다." } : r);
      }
      setScore(r.score);
      setStatus(`채점이 끝났습니다. ${r.score.total}점.`);
    } finally {
      setBusy(null);
    }
  }

  if (noticeSeen === null) return null;
  if (!noticeSeen && !noticeDismissed) {
    return (
      <Card data-testid="ai-notice">
        <CardHeader>
          <CardTitle className="text-base">로컬 모델 채점 — 참고용입니다</CardTitle>
        </CardHeader>
        <CardContent className="space-y-3 text-sm text-slate-700">
          <ul className="list-disc space-y-1 pl-5">
            <li>
              이 Mac 의 로컬 모델(<code>{model}</code>)이 질문하고 채점합니다. 답은 이 컴퓨터 밖으로 나가지 않고, 비용도 없습니다.
            </li>
            <li>작은 모델이라 틀릴 수 있습니다. 점수마다 근거 인용(답의 구간·카드의 구간)을 같이 보여 주니 직접 확인하세요.</li>
            <li>AI 점수는 아직 준비도에 반영하지 않습니다 (평가 세트 검증 전, 오너 결정 11).</li>
            <li>답 한 번에 수십 초가 걸릴 수 있습니다. 모델을 쓸 수 없으면 자가평가로 진행합니다.</li>
          </ul>
          <Button type="button" variant="primary" onClick={acknowledge} data-testid="ai-notice-ok">
            알겠습니다
          </Button>
        </CardContent>
      </Card>
    );
  }

  return (
    <div className="space-y-4" data-testid="ai-interviewer">
      <p className="sr-only" role="status" aria-live="polite" data-testid="ai-status">
        {status}
      </p>
      {error && (
        <div role="alert" data-testid="ai-error" className="space-y-1 rounded-lg border border-rose-200 bg-rose-50 px-3 py-2 text-sm text-rose-800">
          <p>{error.message}</p>
          {error.selfGrade && (
            <Link href={`/questions/${cardId}`} className="underline underline-offset-2" data-testid="ai-self-grade-link">
              자가평가로 진행
            </Link>
          )}
          {error.code === "AI_MOCK_MISMATCH" && (
            <Button type="button" variant="outline" size="sm" disabled={busy !== null} onClick={() => void start(null, lastFirst.current)} data-testid="ai-start-standalone">
              세션 없이 시작
            </Button>
          )}
        </div>
      )}

      {!session ? (
        <Card>
          <CardContent className="space-y-3 pt-6">
            <Markdown className="text-sm">{promptMd}</Markdown>
            <div className="flex flex-wrap gap-2" role="group" aria-label="답하는 방법">
              {problems.length > 0 && (
                <Button
                  type="button"
                  size="sm"
                  variant={mode === "code" ? "secondary" : "ghost"}
                  aria-pressed={mode === "code"}
                  onClick={() => setMode("code")}
                  data-testid="ai-mode-code"
                >
                  코드로 답하기
                </Button>
              )}
              <Button type="button" size="sm" variant={mode === "talk" ? "secondary" : "ghost"} aria-pressed={mode === "talk"} onClick={() => setMode("talk")} data-testid="ai-mode-talk">
                말로 답하기
              </Button>
              <Button
                type="button"
                size="sm"
                variant={mode === "whiteboard" ? "secondary" : "ghost"}
                aria-pressed={mode === "whiteboard"}
                onClick={() => setMode("whiteboard")}
                data-testid="ai-mode-whiteboard"
              >
                화이트보드로 답하기
              </Button>
            </div>
            {mode === "talk" ? (
              <Button ref={startRef} type="button" variant="primary" disabled={busy !== null} onClick={() => void start()} data-testid="ai-start">
                {busy === "start" ? "시작하는 중…" : "면접 시작"}
              </Button>
            ) : mode === "whiteboard" ? (
              <WhiteboardInput cardId={cardId} busy={busy !== null} onStart={(drawing, explanation) => void start(mockSessionId, { drawing, explanation })} />
            ) : (
              <CodeInput cardId={cardId} problems={problems} busy={busy !== null} onStart={(c, explanation) => void start(mockSessionId, { coding: c, explanation })} />
            )}
          </CardContent>
        </Card>
      ) : (
        <Card>
          <CardContent className="space-y-3 pt-6">
            {coding && (
              <details className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-sm" data-testid="ai-code" open>
                <summary className="cursor-pointer text-xs font-medium text-slate-700">제출한 코드와 숨은 테스트 결과 (서버가 실행)</summary>
                <pre className="mt-2 overflow-x-auto rounded bg-white p-2 font-mono text-xs leading-5 text-slate-900">{coding.code}</pre>
                <div className="mt-2">
                  <JudgeResultView result={coding.judge} testId="ai-judge" />
                </div>
              </details>
            )}
            {drawing && (
              <details className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-sm" data-testid="ai-drawing">
                <summary className="cursor-pointer text-xs font-medium text-slate-700">그림 판독 (면접관이 질문 근거로만 봅니다)</summary>
                <p className="mt-1 whitespace-pre-wrap text-slate-800 [overflow-wrap:anywhere]">{drawing}</p>
              </details>
            )}
            <ol className="space-y-3" data-testid="ai-transcript">
              {turns.map((t, i) =>
                t.kind === "question" ? (
                  <li key={i} className="rounded-lg border border-indigo-100 bg-indigo-50/50 p-3" data-testid="ai-question" data-target={t.target}>
                    <p className="text-xs font-medium text-indigo-800">
                      면접관 · {targetLabel(t.target)}
                      {!t.fromModel && t.target !== "main" ? " (카드 질문)" : ""}
                    </p>
                    <div className="mt-1 text-sm text-slate-900 [overflow-wrap:anywhere]">{t.target === "main" ? <Markdown>{t.text}</Markdown> : t.text}</div>
                  </li>
                ) : (
                  <li key={i} className="ml-6 whitespace-pre-wrap rounded-lg [overflow-wrap:anywhere] border border-slate-200 bg-white p-3 text-sm text-slate-800" data-testid="ai-answer">
                    {t.text}
                  </li>
                )
              )}
            </ol>

            {awaiting && score === null && (
              <div className="space-y-2">
                <label htmlFor="ai-draft" className="text-xs text-slate-600">
                  내 답 ({bytes}/{MAX_ANSWER_BYTES} 바이트)
                </label>
                <Textarea
                  ref={draftRef}
                  id="ai-draft"
                  value={draft}
                  onChange={(e) => setDraft(e.target.value)}
                  rows={6}
                  disabled={busy !== null}
                  data-testid="ai-draft"
                />
                <div className="flex flex-wrap items-center gap-2">
                  <Button
                    type="button"
                    variant="primary"
                    disabled={busy !== null || !draft.trim() || bytes > MAX_ANSWER_BYTES}
                    onClick={() => void send()}
                    data-testid="ai-send"
                  >
                    {busy === "answer" ? "면접관이 읽는 중…" : "답하기"}
                  </Button>
                  {canGrade && (
                    <Button type="button" variant="outline" disabled={busy !== null} onClick={() => void grade()} data-testid="ai-grade-early">
                      여기서 끝내고 채점
                    </Button>
                  )}
                  <span className="text-xs text-slate-500" data-testid="ai-progress">
                    꼬리질문 {answeredFollowUps}/{session.max} (최소 {session.min})
                  </span>
                </div>
              </div>
            )}

            {!awaiting && score === null && (
              <div className="flex flex-wrap items-center gap-2">
                <p className="text-sm text-slate-700">면접이 끝났습니다.</p>
                <Button type="button" variant="primary" disabled={busy !== null} onClick={() => void grade()} data-testid="ai-grade">
                  {busy === "grade" ? "채점하는 중… (최대 몇 분)" : "채점하기"}
                </Button>
              </div>
            )}
          </CardContent>
        </Card>
      )}

      {score && <ScoreView score={score} headingRef={scoreRef} />}
    </div>
  );
}

function Quote({ label, text, testId }: { label: string; text: string; testId: string }) {
  return (
    <span className="inline-flex max-w-full flex-wrap items-baseline gap-1 rounded border border-slate-200 bg-slate-50 px-1.5 py-0.5 text-xs" data-testid={testId}>
      <span className="font-medium text-slate-600">{label}</span>
      <q className="break-words text-slate-900" data-testid={`${testId}-quote`}>
        {text}
      </q>
    </span>
  );
}

function BasisChip({ basis }: { basis: AiBasis }) {
  return (
    <span data-field={basis.field}>
      <Quote label={`카드 · ${fieldLabel(basis.field)}`} text={basis.quote} testId="ai-basis" />
    </span>
  );
}

function AxisRow({ label, axis, testId }: { label: string; axis: AiAxis | null; testId: string }) {
  return (
    <li className="space-y-1" data-testid={testId}>
      <p className="text-sm">
        <span className="font-medium text-slate-800">{label}</span>{" "}
        {axis ? <strong className="tabular-nums">{axis.score}/4</strong> : <span className="text-slate-500">근거 없음 (해당 없음)</span>}
      </p>
      {axis && (
        <div className="flex flex-wrap gap-1">
          <Quote label="답" text={axis.answerQuote} testId="ai-answer-quote" />
          {axis.basis && <BasisChip basis={axis.basis} />}
        </div>
      )}
    </li>
  );
}

function ScoreView({ score, headingRef }: { score: AiScore; headingRef: React.Ref<HTMLHeadingElement> }) {
  const v = VERDICT[score.verdict];
  return (
    <Card data-testid="ai-score" className="[overflow-wrap:anywhere]">
      <CardHeader>
        <h2 ref={headingRef} tabIndex={-1} className="sr-only">
          채점 결과
        </h2>
        <CardTitle className="flex flex-wrap items-center gap-2 text-base">
          <span>
            <strong data-testid="ai-total" className="tabular-nums">
              {score.total}
            </strong>
            /10
          </span>
          <Badge variant={v.variant} data-testid="ai-verdict">
            {v.label}
          </Badge>
          <span className="text-xs font-normal text-slate-500" data-testid="ai-readiness-score">
            준비도 환산 {score.readinessScore}/4 (참고용)
          </span>
          {score.cached && <span className="text-xs font-normal text-slate-500">저장된 채점</span>}
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-4 text-sm">
        <section>
          <h3 className="text-xs font-semibold text-slate-600">채점 기준</h3>
          <ul className="mt-1 space-y-2" data-testid="ai-criteria">
            {score.criteria.map((c) => (
              <li key={c.id} data-testid={`ai-criterion-${c.id}`} className="space-y-1">
                <p>
                  <strong className="tabular-nums">
                    {c.awarded}/{c.points}
                  </strong>{" "}
                  <span className="text-slate-800">{c.desc}</span>
                  {score.uncited.includes(c.id) && (
                    <Badge variant="danger" className="ml-1" data-testid={`ai-uncited-${c.id}`}>
                      근거가 답에 없어 0점
                    </Badge>
                  )}
                </p>
                {c.evidence && c.awarded > 0 && <Quote label="답" text={c.evidence} testId="ai-evidence" />}
              </li>
            ))}
          </ul>
        </section>
        {score.deductions.length > 0 && (
          <section>
            <h3 className="text-xs font-semibold text-slate-600">감점</h3>
            <ul className="mt-1 list-disc pl-5" data-testid="ai-deductions">
              {score.deductions.map((d, i) => (
                <li key={i}>
                  {d.desc} ({d.points})
                </li>
              ))}
            </ul>
          </section>
        )}
        {score.mustHaveMissing.length > 0 && (
          <p className="text-slate-700" data-testid="ai-must-have-missing">
            빠진 필수 개념: {score.mustHaveMissing.join(", ")}
          </p>
        )}
        <section>
          <h3 className="text-xs font-semibold text-slate-600">피드백 축 (1–4)</h3>
          <ul className="mt-1 space-y-2" data-testid="ai-axes">
            {AXES.map((a) => (
              <AxisRow key={a.key} label={a.label} axis={score.axes[a.key]} testId={`ai-axis-${a.key}`} />
            ))}
          </ul>
        </section>
        {score.feedbackKo && (
          <section>
            <h3 className="text-xs font-semibold text-slate-600">피드백</h3>
            <p className="mt-1 whitespace-pre-wrap text-slate-800" data-testid="ai-feedback">
              {score.feedbackKo}
            </p>
          </section>
        )}
        {score.outsideCardNote && (
          <aside className="rounded-lg border border-amber-200 bg-amber-50 p-3" data-testid="ai-outside-note">
            <p className="text-xs font-semibold text-amber-900">카드 밖 의견 — 점수에 반영하지 않음</p>
            <p className="mt-1 whitespace-pre-wrap text-amber-900">{score.outsideCardNote}</p>
          </aside>
        )}
      </CardContent>
    </Card>
  );
}
