"use server";

import {
  MAX_ANSWER_BYTES,
  MAX_CODE_BYTES,
  MAX_DRAWING_CHARS,
  MAX_IMAGE_BASE64,
  readDrawing,
  createAiSession,
  getAiSession,
  gradeAiSession,
  postAiAnswer,
  runJudge,
  type AiAnswered,
  type AiSessionExtra,
  type AiCreated,
  type AiScore,
  type AiTurn,
  type JudgeResult,
} from "@/lib/interview/ai-api";
import { mockApiUrl } from "@/lib/interview/api";
import { BAD, NO_API, failure, type AiFail } from "@/lib/interview/ai-fail";
import { ReviewApiError, isValidCardId } from "@/lib/review/api";

export type { AiFail };

/**
 * AI 면접관 Server Action (docs/API.md §8.3). 토큰은 web 서버에만 있다. 클라이언트 값은 다시 검증한다.
 * 모델을 못 쓰면(꺼짐·바쁨·시간 초과·형식 오류) 아무것도 저장되지 않으므로, 화면은 같은 답을 다시 보내거나
 * 자가평가로 넘어가면 된다.
 */

function sessionOk(id: unknown): id is number {
  return typeof id === "number" && Number.isSafeInteger(id) && id > 0;
}

export type StartAiResult = { ok: true; session: AiCreated } | AiFail;

/** 줄바꿈·탭 말고 제어 문자가 없는지 (서버와 같은 규칙). */
function plainText(s: string): boolean {
  return !/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f]/.test(s);
}

const SLUG = /^[a-z][a-z0-9_]{0,39}$/;

/** 코드가 서버 규칙(1–8192 바이트, 줄바꿈·탭 말고 제어 문자 없음)에 맞는지. */
function codeOk(code: unknown): code is string {
  return typeof code === "string" && code.trim().length > 0 && new TextEncoder().encode(code).length <= MAX_CODE_BYTES && plainText(code);
}

/** extra 를 검증한다: null | {drawing} | {coding: {problem, code}}. 틀리면 사용자에게 보일 문장. */
function sessionExtra(extra: unknown): AiSessionExtra | undefined | string {
  if (extra === null) return undefined;
  if (typeof extra !== "object") return "잘못된 요청입니다.";
  const e = extra as Record<string, unknown>;
  if ("drawing" in e) {
    const d = typeof e.drawing === "string" ? e.drawing.trim() : "";
    if (!d || [...d].length > MAX_DRAWING_CHARS || !plainText(d)) return `그림 설명은 1–${MAX_DRAWING_CHARS}자여야 합니다.`;
    return { drawing: d };
  }
  const c = e.coding as Record<string, unknown> | undefined;
  if (c && typeof c === "object" && typeof c.problem === "string" && SLUG.test(c.problem)) {
    if (!codeOk(c.code)) return `코드는 1–${MAX_CODE_BYTES} 바이트여야 합니다.`;
    return { coding: { problem: c.problem, code: c.code } };
  }
  return "잘못된 요청입니다.";
}

/**
 * extra: 화이트보드 판독 {drawing}(후보자가 확인·수정한 글, 질문 근거로만) 또는 손코딩 {coding: {problem, code}}
 * (서버가 숨은 테스트를 직접 돌린다).
 */
export async function startAi(cardId: unknown, mockSessionId: unknown, extra: unknown = null): Promise<StartAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof cardId !== "string" || !isValidCardId(cardId) || (mockSessionId !== null && !sessionOk(mockSessionId))) return BAD;
  const x = sessionExtra(extra);
  if (typeof x === "string") return { ok: false, message: x };
  try {
    return { ok: true, session: await createAiSession(base, cardId, mockSessionId ?? undefined, x) };
  } catch (e) {
    // 카드·id 는 위에서 검증했으므로 이 400 은 모의 세션 연결 문제다 (끝났거나 이 카드가 없다).
    if (mockSessionId !== null && e instanceof ReviewApiError && e.code === "INVALID_BODY") {
      console.error(e);
      return { ok: false, code: "AI_MOCK_MISMATCH", message: "모의면접 세션이 끝났거나 이 문항이 그 세션에 없습니다. 세션 없이 시작할 수 있습니다." };
    }
    return failure(e, "면접을 시작하지 못했습니다. 잠시 후 다시 시도하세요.");
  }
}

export type AnswerAiResult = { ok: true; answered: AiAnswered } | AiFail;

export async function answerAi(sessionId: unknown, text: unknown, expectedTurns: unknown): Promise<AnswerAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (!sessionOk(sessionId) || typeof text !== "string" || typeof expectedTurns !== "number" || !Number.isSafeInteger(expectedTurns) || expectedTurns < 1) {
    return BAD;
  }
  const t = text.trim();
  if (!t || new TextEncoder().encode(t).length > MAX_ANSWER_BYTES) return { ok: false, message: "답은 1–8192 바이트여야 합니다." };
  try {
    return { ok: true, answered: await postAiAnswer(base, sessionId, t, expectedTurns) };
  } catch (e) {
    return failure(e, "답을 보내지 못했습니다. 같은 답을 다시 보내세요.");
  }
}

export type ReadDrawingResult = { ok: true; drawingSummary: string } | AiFail;

const BASE64 = /^[A-Za-z0-9+/]+={0,2}$/;

/** 화이트보드 사진·캔버스 판독. image: 브라우저가 줄이고 EXIF 를 지운 JPEG 의 base64. */
export async function readDrawingAction(cardId: unknown, image: unknown): Promise<ReadDrawingResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof cardId !== "string" || !isValidCardId(cardId) || typeof image !== "string" || image.length > MAX_IMAGE_BASE64 || !BASE64.test(image)) {
    return { ok: false, message: "그림을 읽을 수 없습니다 (JPEG·PNG, 900 KB 이하)." };
  }
  try {
    return { ok: true, drawingSummary: (await readDrawing(base, cardId, image)).drawingSummary };
  } catch (e) {
    return failure(e, "그림을 읽지 못했습니다. 설명만 적고 시작할 수 있습니다.");
  }
}

export type JudgeActionResult = { ok: true; result: JudgeResult } | AiFail;

/** 숨은 테스트만 돌린다 (세션 없음). 몇 번이든 돌려 볼 수 있다. */
export async function judgeAction(cardId: unknown, problem: unknown, code: unknown): Promise<JudgeActionResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof cardId !== "string" || !isValidCardId(cardId) || typeof problem !== "string" || !SLUG.test(problem)) return BAD;
  if (!codeOk(code)) return { ok: false, message: `코드는 1–${MAX_CODE_BYTES} 바이트여야 합니다.` };
  try {
    return { ok: true, result: await runJudge(base, cardId, problem, code) };
  } catch (e) {
    return failure(e, "코드를 판정하지 못했습니다. 다시 실행하세요.");
  }
}

export type ReloadAiResult = { ok: true; turns: AiTurn[] } | AiFail;

/** 응답을 잃었을 때(전송 오류·AI_SESSION_CHANGED) 서버 기록으로 화면을 다시 맞춘다. */
export async function reloadAi(sessionId: unknown): Promise<ReloadAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (!sessionOk(sessionId)) return BAD;
  try {
    return { ok: true, turns: (await getAiSession(base, sessionId)).turns };
  } catch (e) {
    return failure(e, "면접 기록을 다시 읽지 못했습니다. 새로고침하세요.");
  }
}

export type GradeAiResult = { ok: true; score: AiScore } | AiFail;

export async function gradeAi(sessionId: unknown): Promise<GradeAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (!sessionOk(sessionId)) return BAD;
  try {
    return { ok: true, score: await gradeAiSession(base, sessionId) };
  } catch (e) {
    return failure(e, "채점하지 못했습니다. 잠시 후 다시 시도하세요.");
  }
}
