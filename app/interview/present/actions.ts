"use server";

import {
  AUDIO_TYPES,
  MAX_AUDIO_BYTES,
  MAX_TALK_CHARS,
  MAX_TOPIC_CHARS,
  TARGET_MINUTES,
  createAudioTalk,
  createTextTalk,
  evaluateTalk,
  type AudioType,
  type TalkEvaluation,
  type TalkSubject,
  type TalkView,
  type TargetMinutes,
} from "@/lib/interview/ai-api";
import { mockApiUrl } from "@/lib/interview/api";
import { BAD, NO_API, failure, type AiFail } from "@/lib/interview/ai-fail";
import { ReviewApiError, isValidCardId } from "@/lib/review/api";

/**
 * 발표 연습 Server Action (docs/API.md §8.4). 토큰은 web 서버에만 있다. 클라이언트 값은 서버 규칙대로 다시 검증한다.
 * 녹음은 여기서 Rust 서버로 넘기기만 한다 (web 도 저장·로그하지 않는다).
 */

export type TalkResult = { ok: true; talk: TalkView } | AiFail;
export type EvaluateResult = { ok: true; evaluation: TalkEvaluation } | AiFail;

/** 줄바꿈·탭 말고 제어 문자가 없는지 (서버와 같은 규칙). */
function plainText(s: string): boolean {
  return !/[\u0000-\u0008\u000b\u000c\u000e-\u001f\u007f-\u009f]/.test(s);
}

/** {cardId} | {topic}, 둘 중 하나만 (docs/API.md §8.4). 주제는 한 줄(제어 문자·줄바꿈 없음) 1–200자. */
function subjectOf(cardId: unknown, topic: unknown): TalkSubject | string {
  const hasCard = typeof cardId === "string" && cardId !== "";
  const hasTopic = typeof topic === "string" && topic.trim() !== "";
  if ((cardId !== null && cardId !== undefined && typeof cardId !== "string") || (topic !== null && topic !== undefined && typeof topic !== "string")) {
    return "잘못된 요청입니다.";
  }
  if (hasCard && hasTopic) return "잘못된 요청입니다.";
  if (hasCard) return isValidCardId(cardId) ? { cardId } : "잘못된 요청입니다.";
  const t = typeof topic === "string" ? topic.trim() : "";
  if (!t || [...t].length > MAX_TOPIC_CHARS || /[\u0000-\u001f\u007f-\u009f\ufffd]/.test(t)) {
    return `주제는 한 줄, 1–${MAX_TOPIC_CHARS}자여야 합니다.`;
  }
  return { topic: t };
}

/** 글 발표는 숫자, 녹음 form 은 "3"·"5"·"10" 문자열만. */
function minutesOf(m: unknown): TargetMinutes | undefined {
  return TARGET_MINUTES.find((x) => x === m || (typeof m === "string" && m === String(x)));
}

function talkFailure(e: unknown, fallback: string, audio: boolean): AiFail {
  if (e instanceof ReviewApiError) {
    if (e.status === 413)
      return {
        ok: false,
        code: "PAYLOAD_TOO_LARGE",
        message: "녹음이 12 MB 를 넘습니다. 10분 안으로 다시 녹음하세요.",
      };
    if (audio && e.code === "AI_TIMEOUT") {
      console.error(e);
      return {
        ok: false,
        code: "AI_TIMEOUT",
        message: "전사가 제시간에 끝나지 않았습니다 (다른 AI 호출과 GPU 를 나눠 씀). 잠시 뒤 같은 녹음을 다시 제출하거나 글로 발표하세요.",
      };
    }
    if (audio && e.code === "AI_BUSY") {
      console.error(e);
      return { ok: false, code: "AI_BUSY", message: "다른 녹음이나 AI 호출이 진행 중입니다. 잠시 뒤 같은 녹음을 다시 제출하세요." };
    }
    if (audio && e.code === "INVALID_BODY") {
      console.error(e);
      return {
        ok: false,
        code: "INVALID_BODY",
        message: "녹음을 읽지 못했습니다 (잘렸거나, 10분 30초를 넘었거나, 말소리가 없음). 다시 녹음하거나 글로 발표하세요.",
      };
    }
  }
  return failure(e, fallback);
}

/** 글 발표. 시간은 서버가 음절로 추정한다. */
export async function startTextTalk(cardId: unknown, topic: unknown, minutes: unknown, text: unknown): Promise<TalkResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  const subject = subjectOf(cardId, topic);
  if (typeof subject === "string") return { ok: false, message: subject };
  const m = minutesOf(minutes);
  if (!m || typeof minutes !== "number" || typeof text !== "string") return BAD;
  const t = text.trim();
  if (!t || [...t].length > MAX_TALK_CHARS || !plainText(t))
    return {
      ok: false,
      message: `발표 글은 1–${MAX_TALK_CHARS}자여야 합니다.`,
    };
  try {
    return { ok: true, talk: await createTextTalk(base, subject, m, t) };
  } catch (e) {
    return talkFailure(e, "발표를 저장하지 못했습니다. 다시 시도하세요.", false);
  }
}

/** 녹음 발표: form 의 audio(Blob)·cardId|topic·minutes. 녹음 형식은 서버가 머리 바이트로 다시 확인한다. */
export async function startAudioTalk(form: FormData): Promise<TalkResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  const subject = subjectOf(form.get("cardId"), form.get("topic"));
  if (typeof subject === "string") return { ok: false, message: subject };
  const m = minutesOf(form.get("minutes"));
  const audio = form.get("audio");
  if (!m || !(audio instanceof Blob)) return BAD;
  // 코덱 매개변수를 뗀 형식 (audio/webm;codecs=opus → audio/webm).
  const type = AUDIO_TYPES.find((t) => t === audio.type.split(";")[0].trim().toLowerCase()) as AudioType | undefined;
  if (!type)
    return {
      ok: false,
      message: "이 브라우저의 녹음 형식은 지원하지 않습니다 (webm·mp4·ogg·wav). 글로 발표하세요.",
    };
  if (audio.size === 0) return { ok: false, message: "녹음이 비어 있습니다. 다시 녹음하세요." };
  if (audio.size > MAX_AUDIO_BYTES)
    return {
      ok: false,
      code: "PAYLOAD_TOO_LARGE",
      message: "녹음이 12 MB 를 넘습니다. 10분 안으로 다시 녹음하세요.",
    };
  try {
    return {
      ok: true,
      talk: await createAudioTalk(base, subject, m, await audio.arrayBuffer(), type),
    };
  } catch (e) {
    return talkFailure(e, "녹음을 전사하지 못했습니다. 다시 보내거나 글로 발표하세요.", true);
  }
}

/** 한 번만 모델이 평가한다. 실패하면 발표는 남아 있으니 같은 발표로 다시 부르면 된다. */
export async function evaluateTalkAction(presentationId: unknown): Promise<EvaluateResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof presentationId !== "number" || !Number.isSafeInteger(presentationId) || presentationId < 1) return BAD;
  try {
    return { ok: true, evaluation: await evaluateTalk(base, presentationId) };
  } catch (e) {
    return talkFailure(e, "평가하지 못했습니다. 같은 발표로 다시 평가하세요.", false);
  }
}
