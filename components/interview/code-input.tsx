"use client";

import * as React from "react";
import { judgeAction } from "@/app/interview/ai/actions";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import type { JudgeResult } from "@/lib/interview/ai-api";

const MAX_CODE_BYTES = 8192;

export type CodingProblemRef = { slug: string; title: string };

/** 숨은 테스트 결과 한 덩어리. 면접 화면과 코드 입력 화면이 같이 쓴다. */
export function JudgeResultView({ result, testId = "code-result" }: { result: JudgeResult; testId?: string }) {
  const all = result.passed === result.total && !result.compileError;
  const f = result.firstFailure;
  return (
    <div
      className={`space-y-1 rounded-lg border p-3 text-sm [overflow-wrap:anywhere] ${all ? "border-emerald-200 bg-emerald-50 text-emerald-900" : "border-amber-200 bg-amber-50 text-amber-950"}`}
      data-testid={testId}
    >
      <p className="font-semibold">
        숨은 테스트 <span data-testid="code-passed">{result.passed}</span>/{result.total} 통과
        {result.timedOut ? " · 시간 초과" : ""}
      </p>
      {result.compileError && <p className="font-mono text-xs">실행 전 오류: {result.compileError}</p>}
      {f && (
        <dl className="grid grid-cols-[auto_1fr] gap-x-2 font-mono text-xs" data-testid="code-failure">
          <dt className="font-sans text-slate-600">입력</dt>
          <dd>{f.input}</dd>
          <dt className="font-sans text-slate-600">기대</dt>
          <dd>{f.expected}</dd>
          {f.actual !== undefined && (
            <>
              <dt className="font-sans text-slate-600">실제</dt>
              <dd>{f.actual}</dd>
            </>
          )}
          {f.error && (
            <>
              <dt className="font-sans text-slate-600">오류</dt>
              <dd>{f.error}</dd>
            </>
          )}
        </dl>
      )}
    </div>
  );
}

/**
 * 손코딩 답 (docs/AI_INTERVIEWER.md §5.4 B2). 자동완성·린트 없는 고정폭 입력란이 요구사항이라 편집기 라이브러리를 쓰지 않는다.
 * Tab 은 공백 4칸을 넣는다. Esc 를 누른 뒤의 Tab 은 포커스를 옮긴다 (키보드 사용자가 입력란에 갇히지 않게).
 * 정답은 서버가 숨은 테스트로 판정한다. 면접을 시작하면 서버가 그 코드를 다시 돌려 결과를 세션에 남긴다.
 */
export function CodeInput({
  cardId,
  problems,
  busy,
  onStart,
}: {
  cardId: string;
  problems: CodingProblemRef[];
  busy: boolean;
  onStart: (coding: { problem: string; code: string }, explanation: string) => void;
}) {
  const [problem, setProblem] = React.useState(problems[0]?.slug ?? "");
  const [code, setCode] = React.useState("");
  const [explanation, setExplanation] = React.useState("");
  const [running, setRunning] = React.useState(false);
  const [result, setResult] = React.useState<JudgeResult | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const escaped = React.useRef(false);
  // Bumped on every edit: a run that comes back after the code or problem changed is dropped
  // (it would show a verdict for code that is no longer there).
  const edits = React.useRef(0);
  const bytes = new TextEncoder().encode(code).length;

  function keyDown(e: React.KeyboardEvent<HTMLTextAreaElement>) {
    if (e.key === "Escape") {
      escaped.current = true;
      return;
    }
    if (e.key !== "Tab" || e.shiftKey || escaped.current) {
      escaped.current = false;
      return;
    }
    e.preventDefault();
    const el = e.currentTarget;
    const { selectionStart: a, selectionEnd: b } = el;
    const next = `${code.slice(0, a)}    ${code.slice(b)}`;
    edits.current += 1;
    setCode(next);
    setResult(null);
    requestAnimationFrame(() => el.setSelectionRange(a + 4, a + 4));
  }

  async function run() {
    const at = edits.current;
    setRunning(true);
    setError(null);
    try {
      const r = await judgeAction(cardId, problem, code).catch(() => ({ ok: false as const, message: "응답을 받지 못했습니다. 다시 실행하세요." }));
      if (at !== edits.current) return;
      if (!r.ok) return setError(r.message);
      setResult(r.result);
    } finally {
      setRunning(false);
    }
  }

  const ready = code.trim().length > 0 && bytes <= MAX_CODE_BYTES;
  const canStart = !busy && !running && ready && explanation.trim().length > 0;

  return (
    <div className="space-y-3" data-testid="code-input">
      {problems.length > 1 ? (
        <div className="space-y-1">
          <label htmlFor="code-problem" className="text-xs font-semibold text-slate-700">
            문제
          </label>
          <select
            id="code-problem"
            value={problem}
            onChange={(e) => {
              edits.current += 1;
              setProblem(e.target.value);
              setResult(null);
            }}
            className="block w-full rounded-md border border-slate-300 bg-white px-2 py-1.5 text-sm"
            data-testid="code-problem"
          >
            {problems.map((p) => (
              <option key={p.slug} value={p.slug}>
                {p.title}
              </option>
            ))}
          </select>
        </div>
      ) : (
        <p className="text-sm font-semibold text-slate-800" data-testid="code-problem-title">
          {problems[0]?.title}
        </p>
      )}

      <div className="space-y-1">
        <label htmlFor="code-editor" className="text-xs font-semibold text-slate-700">
          Python 코드 — 자동완성 없음. Tab 은 공백 4칸, Esc 다음 Tab 은 다음 칸으로
        </label>
        <Textarea
          id="code-editor"
          value={code}
          onChange={(e) => {
            edits.current += 1;
            setCode(e.target.value);
            setResult(null);
          }}
          onKeyDown={keyDown}
          rows={14}
          wrap="off"
          spellCheck={false}
          autoComplete="off"
          autoCorrect="off"
          autoCapitalize="off"
          className="overflow-x-auto font-mono text-xs leading-5"
          data-testid="code-editor"
        />
        <p className={`text-xs ${bytes > MAX_CODE_BYTES ? "text-rose-700" : "text-slate-500"}`}>
          {bytes}/{MAX_CODE_BYTES} 바이트
        </p>
      </div>

      <Button type="button" variant="outline" disabled={!ready || running || busy} onClick={() => void run()} data-testid="code-run">
        {running ? "숨은 테스트 실행 중…" : "숨은 테스트 실행"}
      </Button>
      <p role="status" className="sr-only">
        {running ? "숨은 테스트를 실행하는 중입니다." : result ? `숨은 테스트 ${result.passed}/${result.total} 통과` : ""}
      </p>
      {error && (
        <p role="alert" className="text-sm text-rose-700" data-testid="code-error">
          {error}
        </p>
      )}
      {result && <JudgeResultView result={result} />}

      <div className="space-y-1">
        <label htmlFor="code-explanation" className="text-xs font-semibold text-slate-700">
          접근·복잡도 설명 — 점수는 이 설명, 코드, 꼬리질문 답으로 매깁니다. 맞는지는 숨은 테스트만 판정합니다
        </label>
        <Textarea id="code-explanation" value={explanation} onChange={(e) => setExplanation(e.target.value)} rows={4} data-testid="code-explanation" />
      </div>
      <Button type="button" variant="primary" disabled={!canStart} onClick={() => onStart({ problem, code }, explanation.trim())} data-testid="code-start">
        이 코드로 면접 시작
      </Button>
    </div>
  );
}
