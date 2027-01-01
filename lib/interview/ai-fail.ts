import "server-only";

import { ReviewApiError } from "@/lib/review/api";

/**
 * AI Server Action 의 실패 (app/interview/ai/actions.ts, app/interview/present/actions.ts). 서버 오류 코드를
 * 화면 문장으로 바꾼다. 모델을 못 쓰면(꺼짐·바쁨·시간 초과·형식 오류) 아무것도 저장되지 않으므로
 * 화면은 같은 요청을 다시 보내거나 자가평가(발표면 글 발표)로 넘어가면 된다.
 */
export type AiFail = {
  ok: false;
  message: string;
  code?: string;
  selfGrade?: boolean;
};
export const BAD: AiFail = { ok: false, message: "잘못된 요청입니다." };
export const NO_API: AiFail = {
  ok: false,
  message: "AI 면접관 저장소(API)가 연결되지 않았습니다.",
  selfGrade: true,
};

export function failure(e: unknown, fallback: string): AiFail {
  console.error(e);
  if (!(e instanceof ReviewApiError)) return { ok: false, message: fallback };
  const code = e.code;
  switch (code) {
    case "AI_UNAVAILABLE":
      return {
        ok: false,
        code,
        selfGrade: true,
        message:
          "로컬 모델을 쓸 수 없습니다 (Ollama 꺼짐·모델 없음). 자가평가로 진행하세요.",
      };
    case "AI_BUSY":
      return {
        ok: false,
        code,
        message:
          "다른 AI 호출이 진행 중입니다. 잠시 뒤 같은 답을 다시 보내세요.",
      };
    case "AI_TIMEOUT":
      return {
        ok: false,
        code,
        message:
          "로컬 모델이 제시간에 답하지 못했습니다. 같은 답을 다시 보내거나 자가평가로 진행하세요.",
        selfGrade: true,
      };
    case "AI_BAD_OUTPUT":
      return {
        ok: false,
        code,
        message: "모델 답이 형식에 맞지 않았습니다. 다시 시도하세요.",
      };
    case "AI_SESSION_OPEN":
      return {
        ok: false,
        code,
        message: "꼬리질문에 최소 개수만큼 답한 뒤 채점할 수 있습니다.",
      };
    case "AI_SESSION_CHANGED":
      return {
        ok: false,
        code,
        message:
          "화면과 서버 기록이 달라 다시 맞췄습니다. 마지막 질문을 확인하세요.",
      };
    case "AI_SESSION_DONE":
    case "AI_SESSION_GRADED":
      return {
        ok: false,
        code,
        message: "이 면접은 이미 끝났습니다. 채점 결과를 보세요.",
      };
    case "AI_SESSION_NOT_FOUND":
      return {
        ok: false,
        code,
        message: "세션을 찾을 수 없습니다. 새로 시작하세요.",
      };
    case "JUDGE_UNAVAILABLE":
      return {
        ok: false,
        code,
        message:
          "코드 판정기를 쓸 수 없습니다 (judge 서비스 꺼짐). 말로 답하기로 진행하세요.",
      };
    case "JUDGE_BUSY":
      return {
        ok: false,
        code,
        message: "다른 코드를 판정하는 중입니다. 몇 초 뒤 다시 실행하세요.",
      };
    case "STT_UNAVAILABLE":
      return {
        ok: false,
        code,
        message:
          "전사 서버(whisper-server)를 쓸 수 없습니다. 녹음은 보관되지 않으니, 글로 발표하거나 잠시 뒤 다시 녹음하세요.",
      };
    case "AI_PRESENTATION_NOT_FOUND":
      return {
        ok: false,
        code,
        message: "발표를 찾을 수 없습니다. 새로 시작하세요.",
      };
  }
  if (e.status === 401)
    return {
      ok: false,
      message: "API 토큰이 맞지 않습니다 (STUDY_API_TOKEN).",
    };
  if (e.status === 404)
    return {
      ok: false,
      selfGrade: true,
      message:
        "AI 면접관이 꺼져 있습니다 (STUDY_API_TOKEN 이 없으면 AI 라우트가 없다).",
    };
  return { ok: false, message: fallback };
}
