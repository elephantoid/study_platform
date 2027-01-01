"use server";

import {
  MAX_ANSWER_BYTES,
  createAiSession,
  gradeAiSession,
  postAiAnswer,
  type AiAnswered,
  type AiCreated,
  type AiScore,
} from "@/lib/interview/ai-api";
import { mockApiUrl } from "@/lib/interview/api";
import { ReviewApiError, isValidCardId } from "@/lib/review/api";

/**
 * AI 면접관 Server Action (docs/API.md §8.3). 토큰은 web 서버에만 있다. 클라이언트 값은 다시 검증한다.
 * 모델을 못 쓰면(꺼짐·바쁨·시간 초과·형식 오류) 아무것도 저장되지 않으므로, 화면은 같은 답을 다시 보내거나
 * 자가평가로 넘어가면 된다.
 */

export type AiFail = { ok: false; message: string; code?: string; selfGrade?: boolean };
const BAD: AiFail = { ok: false, message: "잘못된 요청입니다." };
const NO_API: AiFail = { ok: false, message: "AI 면접관 저장소(API)가 연결되지 않았습니다.", selfGrade: true };

function failure(e: unknown, fallback: string): AiFail {
  console.error(e);
  if (!(e instanceof ReviewApiError)) return { ok: false, message: fallback };
  const code = e.code;
  switch (code) {
    case "AI_UNAVAILABLE":
      return { ok: false, code, selfGrade: true, message: "로컬 모델을 쓸 수 없습니다 (Ollama 꺼짐·모델 없음). 자가평가로 진행하세요." };
    case "AI_BUSY":
      return { ok: false, code, message: "다른 AI 호출이 진행 중입니다. 잠시 뒤 같은 답을 다시 보내세요." };
    case "AI_TIMEOUT":
      return { ok: false, code, message: "로컬 모델이 제시간에 답하지 못했습니다. 같은 답을 다시 보내거나 자가평가로 진행하세요.", selfGrade: true };
    case "AI_BAD_OUTPUT":
      return { ok: false, code, message: "모델 답이 형식에 맞지 않았습니다. 다시 시도하세요." };
    case "AI_SESSION_OPEN":
      return { ok: false, code, message: "꼬리질문에 최소 개수만큼 답한 뒤 채점할 수 있습니다." };
    case "AI_SESSION_CHANGED":
      return { ok: false, code, message: "다른 창에서 이 세션이 바뀌었습니다. 새로 시작하세요." };
    case "AI_SESSION_DONE":
    case "AI_SESSION_GRADED":
      return { ok: false, code, message: "이 면접은 이미 끝났습니다. 채점 결과를 보세요." };
    case "AI_SESSION_NOT_FOUND":
      return { ok: false, code, message: "세션을 찾을 수 없습니다. 새로 시작하세요." };
  }
  if (e.status === 401) return { ok: false, message: "API 토큰이 맞지 않습니다 (STUDY_API_TOKEN)." };
  if (e.status === 404) return { ok: false, selfGrade: true, message: "AI 면접관이 꺼져 있습니다 (STUDY_API_TOKEN 이 없으면 AI 라우트가 없다)." };
  return { ok: false, message: fallback };
}

function sessionOk(id: unknown): id is number {
  return typeof id === "number" && Number.isSafeInteger(id) && id > 0;
}

export type StartAiResult = { ok: true; session: AiCreated } | AiFail;

export async function startAi(cardId: unknown, mockSessionId: unknown): Promise<StartAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof cardId !== "string" || !isValidCardId(cardId) || (mockSessionId !== null && !sessionOk(mockSessionId))) return BAD;
  try {
    return { ok: true, session: await createAiSession(base, cardId, mockSessionId ?? undefined) };
  } catch (e) {
    return failure(e, "면접을 시작하지 못했습니다. 잠시 후 다시 시도하세요.");
  }
}

export type AnswerAiResult = { ok: true; answered: AiAnswered } | AiFail;

export async function answerAi(sessionId: unknown, text: unknown): Promise<AnswerAiResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (!sessionOk(sessionId) || typeof text !== "string") return BAD;
  const t = text.trim();
  if (!t || new TextEncoder().encode(t).length > MAX_ANSWER_BYTES) return { ok: false, message: "답은 1–8192 바이트여야 합니다." };
  try {
    return { ok: true, answered: await postAiAnswer(base, sessionId, t) };
  } catch (e) {
    return failure(e, "답을 보내지 못했습니다. 같은 답을 다시 보내세요.");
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
