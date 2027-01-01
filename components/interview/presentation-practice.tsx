"use client";

import * as React from "react";
import {
  evaluateTalkAction,
  startAudioTalk,
  startTextTalk,
} from "@/app/interview/present/actions";
import type { AiFail } from "@/app/interview/ai/actions";
import type {
  TalkAxis,
  TalkEvaluation,
  TalkQuestion,
  TalkTiming,
  TalkView,
  TargetMinutes,
} from "@/lib/interview/ai-api";
import { Markdown } from "@/components/common/markdown";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Textarea } from "@/components/ui/textarea";
import {
  TalkRecorder,
  clock,
  recordingBlocker,
  type Recording,
} from "@/components/interview/talk-recorder";

const MINUTES: TargetMinutes[] = [3, 5, 10];
const MAX_TALK_CHARS = 12_000;
const MAX_TOPIC_CHARS = 200;
/** 서버와 같은 기준 (server/src/ai/presentation.rs SYLLABLES_PER_MINUTE). */
const SYLLABLES_PER_MINUTE = 350;

/** 한글 음절 하나씩 + 영문·숫자 덩어리 하나씩 (서버 syllables() 와 같은 규칙). 글 발표의 예상 시간에만 쓴다. */
function syllables(text: string): number {
  let n = 0;
  let run = false;
  for (const c of text) {
    if (c >= "\uac00" && c <= "\ud7a3") {
      n += 1;
      run = false;
    } else if (/[A-Za-z0-9]/.test(c)) {
      if (!run) n += 1;
      run = true;
    } else run = false;
  }
  return n;
}

/** 녹음할 수 없는 이유는 브라우저에서만 안다. 서버 렌더에서는 null (녹음·글 선택을 아직 그리지 않는다). */
const noop = () => () => undefined;

/** Server Action 자체가 실패(연결 끊김·web 재시작)하면 응답이 없다. */
const LOST: AiFail = {
  ok: false,
  code: "LOST",
  message: "응답을 받지 못했습니다. 다시 시도하세요.",
};

export function PresentationPractice({
  cardId,
  cardPromptMd,
  stt,
  model,
}: {
  /** 카드 주제 발표 (10점 루브릭이 있는 서술형). 없으면 자유 주제 (사실 평가 없음, 결정 4). */
  cardId?: string;
  cardPromptMd?: string;
  /** 서버에 전사(whisper-server 비밀 경로)가 설정돼 있다. */
  stt: boolean;
  model: string;
}) {
  const blocker = React.useSyncExternalStore<string | null>(
    noop,
    recordingBlocker,
    () => null,
  );
  const recordOff = stt
    ? blocker
    : '이 서버에는 녹음 전사(whisper-server)가 설정되지 않았습니다 (docs/SELF_HOSTING.md "로컬 AI"). 글로 발표하세요.';
  const [minutes, setMinutes] = React.useState<TargetMinutes>(3);
  const [topic, setTopic] = React.useState("");
  const [picked, setPicked] = React.useState<"record" | "text" | null>(null);
  const [text, setText] = React.useState("");
  const [busy, setBusy] = React.useState<null | "upload" | "text" | "evaluate">(
    null,
  );
  const [error, setError] = React.useState<AiFail | null>(null);
  const [talk, setTalk] = React.useState<TalkView | null>(null);
  const [evaluation, setEvaluation] = React.useState<TalkEvaluation | null>(
    null,
  );
  const resultRef = React.useRef<HTMLHeadingElement>(null);

  // 녹음할 수 없으면 글이 기본이다. 사용자가 고른 것이 있으면 그것.
  const mode = picked ?? (recordOff ? "text" : "record");
  const topicOk =
    cardId !== undefined ||
    (topic.trim().length > 0 && [...topic.trim()].length <= MAX_TOPIC_CHARS);
  const chars = [...text.trim()].length;
  const estimate = (syllables(text) / SYLLABLES_PER_MINUTE) * 60;

  React.useEffect(() => {
    if (evaluation) resultRef.current?.focus();
  }, [evaluation]);

  function subject(): { cardId: string; topic: string } {
    return { cardId: cardId ?? "", topic: topic.trim() };
  }

  async function evaluate(id: number) {
    setBusy("evaluate");
    setError(null);
    const res = await evaluateTalkAction(id).catch(() => LOST);
    setBusy(null);
    if (res.ok) setEvaluation(res.evaluation);
    else setError(res);
  }

  async function created(res: Awaited<ReturnType<typeof startTextTalk>>) {
    if (!res.ok) {
      setBusy(null);
      setError(res);
      return;
    }
    setTalk(res.talk);
    await evaluate(res.talk.presentationId);
  }

  async function submitText() {
    setBusy("text");
    setError(null);
    const s = subject();
    await created(
      await startTextTalk(s.cardId, s.topic, minutes, text).catch(() => LOST),
    );
  }

  async function submitAudio(r: Recording) {
    setBusy("upload");
    setError(null);
    const s = subject();
    const form = new FormData();
    form.append("audio", r.blob, "talk");
    form.append("cardId", s.cardId);
    form.append("topic", s.topic);
    form.append("minutes", String(minutes));
    await created(await startAudioTalk(form).catch(() => LOST));
  }

  function again() {
    setTalk(null);
    setEvaluation(null);
    setError(null);
    setText("");
  }

  const locked = busy !== null || talk !== null;

  return (
    <div className="space-y-4">
      <Card data-testid="present-setup">
        <CardHeader>
          <CardTitle className="text-base">주제와 시간</CardTitle>
        </CardHeader>
        <CardContent className="space-y-4 text-sm">
          {cardId ? (
            <div className="space-y-1" data-testid="present-card">
              <p className="text-xs font-semibold text-slate-600">
                카드 주제 · 카드의 함정·꼬리질문에 대비했는지도 봅니다
              </p>
              <div className="rounded-lg border border-slate-200 bg-slate-50 p-3">
                <Markdown>{cardPromptMd ?? ""}</Markdown>
              </div>
            </div>
          ) : (
            <label className="block space-y-1">
              <span className="text-xs font-semibold text-slate-600">
                자유 주제 (한 줄) · 카드가 없어 내용의 사실은 평가하지 않습니다
              </span>
              <input
                type="text"
                value={topic}
                onChange={(e) =>
                  setTopic(e.target.value.replace(/[\r\n]+/g, " "))
                }
                maxLength={MAX_TOPIC_CHARS}
                disabled={locked}
                placeholder="예: 우리 팀의 캐시 무효화 전략"
                className="h-10 w-full min-w-0 rounded-md border border-slate-200 bg-white px-3 text-sm disabled:opacity-60"
                data-testid="present-topic"
              />
            </label>
          )}
          <fieldset className="space-y-1">
            <legend className="text-xs font-semibold text-slate-600">
              목표 시간
            </legend>
            <div className="flex flex-wrap gap-2">
              {MINUTES.map((m) => (
                <Button
                  key={m}
                  type="button"
                  size="sm"
                  variant={minutes === m ? "primary" : "outline"}
                  aria-pressed={minutes === m}
                  onClick={() => setMinutes(m)}
                  disabled={locked}
                  data-testid={`present-minutes-${m}`}
                >
                  {m}분
                </Button>
              ))}
            </div>
          </fieldset>
          <p className="text-xs text-slate-500">
            시간·속도·침묵은 서버 코드가 재고, 로컬 모델({model})은 구조·명확성
            {cardId ? "·예상 질문 대비" : ""}만 발표 인용과 함께 평가합니다.
            참고용입니다.
          </p>
        </CardContent>
      </Card>

      {!talk && blocker !== null && (
        <Card data-testid="present-input">
          <CardHeader>
            <CardTitle className="text-base">발표</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 text-sm">
            <div
              className="flex flex-wrap gap-2"
              role="group"
              aria-label="발표 방식"
            >
              <Button
                type="button"
                size="sm"
                variant={mode === "record" ? "primary" : "outline"}
                aria-pressed={mode === "record"}
                onClick={() => setPicked("record")}
                disabled={busy !== null || Boolean(recordOff)}
                data-testid="present-mode-record"
              >
                녹음
              </Button>
              <Button
                type="button"
                size="sm"
                variant={mode === "text" ? "primary" : "outline"}
                aria-pressed={mode === "text"}
                onClick={() => setPicked("text")}
                disabled={busy !== null}
                data-testid="present-mode-text"
              >
                글
              </Button>
            </div>
            {recordOff && (
              <p
                className="rounded-lg border border-slate-200 bg-slate-50 p-3 text-slate-700"
                data-testid="present-no-record"
              >
                {recordOff}
              </p>
            )}
            {mode === "record" && !recordOff ? (
              <TalkRecorder
                targetMinutes={minutes}
                disabled={busy !== null || !topicOk}
                onSubmit={(r) => void submitAudio(r)}
              />
            ) : (
              <div className="space-y-2">
                <label className="block space-y-1">
                  <span className="text-xs font-semibold text-slate-600">
                    발표 원고 (말할 그대로)
                  </span>
                  <Textarea
                    value={text}
                    onChange={(e) => setText(e.target.value)}
                    rows={10}
                    disabled={busy !== null}
                    placeholder="키보드의 🎤 받아쓰기로 말해서 입력할 수 있어요."
                    data-testid="present-text"
                  />
                </label>
                <p
                  className="text-xs text-slate-500 tabular-nums"
                  data-testid="present-text-estimate"
                >
                  {chars.toLocaleString()} / {MAX_TALK_CHARS.toLocaleString()}자
                  · 분당 {SYLLABLES_PER_MINUTE}음절로 읽으면 약{" "}
                  {clock(estimate)} (목표 {minutes}분)
                </p>
                <Button
                  type="button"
                  variant="primary"
                  onClick={() => void submitText()}
                  disabled={
                    busy !== null ||
                    !topicOk ||
                    chars === 0 ||
                    chars > MAX_TALK_CHARS
                  }
                  data-testid="present-submit-text"
                >
                  발표 제출
                </Button>
              </div>
            )}
            {!topicOk && (
              <p className="text-xs text-slate-500">
                자유 주제를 먼저 적으세요.
              </p>
            )}
          </CardContent>
        </Card>
      )}

      <p className="sr-only" aria-live="polite">
        {busy === "upload"
          ? "녹음을 전사하는 중"
          : busy === "evaluate"
            ? "발표를 평가하는 중"
            : ""}
      </p>
      {busy === "upload" && (
        <Progress testId="present-transcribing">
          녹음을 전사하는 중… (10분 녹음이면 약 20초)
        </Progress>
      )}

      {error && (
        <div
          className="space-y-2 rounded-lg border border-rose-200 bg-rose-50 p-3 text-sm text-rose-900"
          role="alert"
          data-testid="present-error"
        >
          <p>{error.message}</p>
          {talk && !evaluation && (
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={() => void evaluate(talk.presentationId)}
              disabled={busy !== null}
              data-testid="present-retry"
            >
              다시 평가
            </Button>
          )}
        </div>
      )}

      {talk && (
        <Card data-testid="present-result">
          <CardHeader>
            <CardTitle className="text-base">
              <span ref={resultRef} tabIndex={-1} className="outline-none">
                발표 결과
              </span>
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-5 text-sm">
            <TimingView timing={evaluation?.timing ?? talk.timing} />
            {busy === "evaluate" && (
              <Progress testId="present-evaluating">
                로컬 모델이 평가하는 중… (1–2분)
              </Progress>
            )}
            {evaluation && (
              <EvaluationView
                evaluation={evaluation}
                card={cardId !== undefined}
              />
            )}
            <details
              className="rounded-lg border border-slate-200 p-3"
              data-testid="present-transcript"
            >
              <summary className="cursor-pointer text-xs font-medium text-slate-700">
                {talk.source === "audio" ? "전사 전문" : "발표 원고"}
              </summary>
              <p className="mt-2 whitespace-pre-wrap break-words text-slate-700">
                {talk.transcript}
              </p>
            </details>
            {evaluation && (
              <Button
                type="button"
                variant="outline"
                onClick={again}
                data-testid="present-again"
              >
                다시 발표
              </Button>
            )}
          </CardContent>
        </Card>
      )}
    </div>
  );
}

function Progress({
  testId,
  children,
}: {
  testId: string;
  children: React.ReactNode;
}) {
  return (
    <p
      className="flex items-center gap-2 text-sm text-slate-600"
      data-testid={testId}
    >
      <span
        className="inline-block size-3 animate-pulse rounded-full bg-indigo-500 motion-reduce:animate-none"
        aria-hidden
      />
      {children}
    </p>
  );
}

const PACE: Record<
  TalkTiming["pace"],
  { label: string; variant: "success" | "warning" }
> = {
  short: { label: "짧음", variant: "warning" },
  onTime: { label: "적정", variant: "success" },
  long: { label: "김", variant: "warning" },
};
const RATE: Record<NonNullable<TalkTiming["rate"]>, string> = {
  slow: "느림",
  normal: "보통",
  fast: "빠름",
};

/** 시간은 서버 코드가 잰 값이다 (모델이 아니다). */
function TimingView({ timing }: { timing: TalkTiming }) {
  const pace = PACE[timing.pace];
  return (
    <section className="space-y-2" data-testid="present-timing">
      <h3 className="text-xs font-semibold text-slate-600">시간 (서버가 잼)</h3>
      <p className="flex flex-wrap items-center gap-2">
        <span className="tabular-nums">
          {timing.source === "audio" ? "녹음" : "예상"} {clock(timing.seconds)}{" "}
          / 목표 {timing.targetMinutes}분
        </span>
        <Badge variant={pace.variant} data-testid="present-pace">
          {pace.label}
        </Badge>
        <span className="text-xs text-slate-500">(±15 % 안이면 적정)</span>
      </p>
      {timing.source === "audio" ? (
        <p className="tabular-nums" data-testid="present-rate">
          분당 {timing.syllablesPerMinute}음절
          {timing.rate ? ` · ${RATE[timing.rate]}` : ""}{" "}
          <span className="text-xs text-slate-500">
            (기준 350, 280 미만 느림·420 초과 빠름)
          </span>
        </p>
      ) : (
        <p className="text-xs text-slate-500">
          글 발표: 분당 {SYLLABLES_PER_MINUTE}음절로 읽는다고 보고 추정했습니다.
          속도·침묵은 녹음 발표에서만 잽니다.
        </p>
      )}
      {timing.longPauses.length > 0 && (
        <p data-testid="present-pauses">
          3초 넘는 침묵 {timing.longPauses.length}번:{" "}
          <span className="tabular-nums">
            {timing.longPauses
              .map((p) => `${clock(p.at)} (${Math.round(p.seconds)}초)`)
              .join(", ")}
          </span>
        </p>
      )}
    </section>
  );
}

const AXES: {
  key: keyof TalkEvaluation["axes"];
  label: string;
  hint: string;
}[] = [
  { key: "structure", label: "구조", hint: "도입·본론·결론, 결론 먼저" },
  { key: "clarity", label: "명확성", hint: "용어 정의·예시" },
  {
    key: "preparedness",
    label: "예상 질문 대비",
    hint: "카드의 함정·꼬리질문",
  },
];

function EvaluationView({
  evaluation,
  card,
}: {
  evaluation: TalkEvaluation;
  card: boolean;
}) {
  return (
    <>
      <section className="space-y-3" data-testid="present-axes">
        <h3 className="text-xs font-semibold text-slate-600">
          전달력 (1–4, 발표 인용이 있는 점수만)
        </h3>
        {AXES.filter((a) => card || a.key !== "preparedness").map((a) => (
          <AxisView
            key={a.key}
            label={a.label}
            hint={a.hint}
            axis={evaluation.axes[a.key]}
            uncited={evaluation.uncited.includes(a.key)}
            testId={`present-axis-${a.key}`}
          />
        ))}
        {evaluation.feedbackKo && (
          <p className="text-slate-800" data-testid="present-feedback">
            {evaluation.feedbackKo}
          </p>
        )}
      </section>
      <section className="space-y-2" data-testid="present-questions">
        <h3 className="text-xs font-semibold text-slate-600">
          청중 질문 (서버가 골랐습니다)
        </h3>
        {evaluation.questions.length === 0 ? (
          <p className="text-slate-500">고를 질문이 없습니다.</p>
        ) : (
          <ol className="space-y-2">
            {evaluation.questions.map((q, i) => (
              <QuestionView key={i} q={q} />
            ))}
          </ol>
        )}
      </section>
    </>
  );
}

function AxisView({
  label,
  hint,
  axis,
  uncited,
  testId,
}: {
  label: string;
  hint: string;
  axis: TalkAxis;
  uncited: boolean;
  testId: string;
}) {
  return (
    <div className="space-y-1" data-testid={testId}>
      <p className="flex flex-wrap items-center gap-2">
        <span className="font-medium text-slate-800">{label}</span>
        <span className="text-xs text-slate-500">{hint}</span>
        {axis.score === null ? (
          <Badge variant="outline">
            {uncited ? "근거 인용 없음 — 점수 없음" : "평가 안 함"}
          </Badge>
        ) : (
          <Badge variant="info" className="tabular-nums">
            {axis.score} / 4
          </Badge>
        )}
      </p>
      {axis.talkQuote && <Quote text={axis.talkQuote} />}
    </div>
  );
}

function Quote({ text }: { text: string }) {
  return (
    <blockquote
      className="border-l-2 border-indigo-200 pl-3 text-slate-700 break-words"
      data-testid="present-quote"
    >
      “{text}”
    </blockquote>
  );
}

function QuestionView({ q }: { q: TalkQuestion }) {
  return (
    <li
      className="space-y-1 rounded-lg border border-slate-200 bg-slate-50 p-3"
      data-testid="present-question"
      data-kind={q.kind}
    >
      <Badge variant={q.kind === "followUp" ? "secondary" : "warning"}>
        {q.kind === "followUp"
          ? "카드 꼬리질문 · 발표가 다루지 않음"
          : "약한 부분"}
      </Badge>
      {q.kind === "followUp" ? (
        <Markdown>{q.text}</Markdown>
      ) : (
        <p className="text-slate-800">{q.text}</p>
      )}
      {q.talkQuote && <Quote text={q.talkQuote} />}
    </li>
  );
}
