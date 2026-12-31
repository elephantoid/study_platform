"use server";

import { getCard, topicName } from "@/lib/content/source";
import { interviewRubric } from "@/lib/content/load";
import type { OpenRubric } from "@/lib/content/self-grade";
import type { CardView, MockAnswerResult, MockFinish, Readiness } from "@/lib/content/types";
import { DOMAIN_ID, MAX_COUNT, createSession, finishSession, getReadiness, mockApiUrl, postAnswer } from "@/lib/interview/api";
import { MAX_ELAPSED_SEC } from "@/lib/interview/timer";
import { ReviewApiError, isRating, isValidCardId } from "@/lib/review/api";

/**
 * 모의면접 Server Action (docs/API.md §6). 토큰은 web 서버에만 있다. 클라이언트 값은 믿지 않고 다시 검증한다.
 * 질문과 답은 따로 나간다: 세션 시작은 질문만, 답(핵심 답·깊은 답·채점 기준·함정·꼬리질문)은 revealMock 으로만.
 */

/** code: 서버 오류 코드(있으면). 화면이 응답을 잃은 재시도(이미 저장됨)를 알아보는 데 쓴다. */
type Fail = { ok: false; message: string; code?: string };
const BAD: Fail = { ok: false, message: "잘못된 요청입니다." };
const NO_API: Fail = { ok: false, message: "모의면접 저장소(API)가 연결되지 않았습니다." };

function failure(e: unknown, fallback: string): Fail {
  console.error(e);
  if (e instanceof ReviewApiError) {
    if (e.status === 401) return { ok: false, message: "API 토큰이 맞지 않아 저장하지 못했습니다 (STUDY_API_TOKEN)." };
    const code = e.code;
    if (code === "MOCK_POOL_EMPTY") return { ok: false, code, message: "이 영역에는 아직 면접 카드가 없습니다." };
    if (code === "MOCK_SESSION_FINISHED") return { ok: false, code, message: "이미 끝난 세션입니다." };
    if (code === "MOCK_ALREADY_ANSWERED") return { ok: false, code, message: "이 문항은 이미 점수가 저장돼 있습니다." };
    if (code === "MOCK_NOTHING_ANSWERED") return { ok: false, code, message: "한 문항 이상 점수를 매긴 뒤 끝낼 수 있습니다." };
  }
  return { ok: false, message: fallback };
}

export type MockQuestion = {
  questionId: string;
  type: CardView["type"];
  topicName: string;
  scopeRef: string;
  suggestedSec: number;
  promptMd: string;
};

export type StartMockResult = { ok: true; sessionId: number; domain: string; poolSize: number; questions: MockQuestion[] } | Fail;

export async function startMock(domain: unknown, count: unknown): Promise<StartMockResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof domain !== "string" || !DOMAIN_ID.test(domain) || typeof count !== "number" || !Number.isInteger(count) || count < 1 || count > MAX_COUNT) {
    return BAD;
  }
  try {
    const s = await createSession(base, domain, count);
    const questions = (
      await Promise.all(
        s.items.map(async (i): Promise<MockQuestion[]> => {
          const card = await getCard(i.questionId);
          if (!card) return [];
          return [{ ...i, topicName: await topicName(i.topicId), promptMd: card.promptMd }];
        })
      )
    ).flat();
    return { ok: true, sessionId: s.sessionId, domain: s.domain, poolSize: s.poolSize, questions };
  } catch (e) {
    return failure(e, "세션을 시작하지 못했습니다. 잠시 후 다시 시도하세요.");
  }
}

export type MockReveal = {
  coreAnswerKo: string;
  explanationMd?: string;
  modelAnswerKo?: string;
  pitfalls: string[];
  references: { title: string; url: string }[];
  coding?: NonNullable<CardView["interview"]>["coding"];
  followUps?: CardView["followUps"];
  rubric: OpenRubric | null;
};

export type RevealMockResult = { ok: true; reveal: MockReveal } | Fail;

/** 답 공개. 면접 카드(interview 블록이 있는 카드)만 받는다. */
export async function revealMock(questionId: unknown): Promise<RevealMockResult> {
  if (typeof questionId !== "string" || !isValidCardId(questionId)) return BAD;
  const card = await getCard(questionId).catch((e: unknown) => {
    console.error(e);
    return null;
  });
  if (!card?.interview) return { ok: false, message: "면접 카드가 아닙니다." };
  const iv = card.interview;
  return {
    ok: true,
    reveal: {
      coreAnswerKo: iv.coreAnswerKo,
      ...(card.explanationMd !== undefined ? { explanationMd: card.explanationMd } : {}),
      ...(card.modelAnswerKo !== undefined ? { modelAnswerKo: card.modelAnswerKo } : {}),
      pitfalls: iv.pitfalls,
      references: iv.references,
      ...(iv.coding ? { coding: iv.coding } : {}),
      ...(card.followUps ? { followUps: card.followUps } : {}),
      rubric: interviewRubric(questionId),
    },
  };
}

export type ScoreMockResult = { ok: true; result: MockAnswerResult } | Fail;

export async function scoreMock(sessionId: unknown, questionId: unknown, score: unknown, elapsed: unknown): Promise<ScoreMockResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (
    typeof sessionId !== "number" ||
    !Number.isSafeInteger(sessionId) ||
    sessionId <= 0 ||
    typeof questionId !== "string" ||
    !isValidCardId(questionId) ||
    !isRating(score) ||
    typeof elapsed !== "number" ||
    !Number.isInteger(elapsed) ||
    elapsed < 0 ||
    elapsed > MAX_ELAPSED_SEC
  ) {
    return BAD;
  }
  try {
    return { ok: true, result: await postAnswer(base, sessionId, questionId, score, elapsed) };
  } catch (e) {
    return failure(e, "점수를 저장하지 못했습니다. 잠시 후 다시 시도하세요.");
  }
}

/** readiness: 끝낸 직후 다시 센 준비도. 다시 세기에 실패하면 null (세션 종료 자체는 성공). */
export type FinishMockResult = { ok: true; finish: MockFinish; readiness: Readiness | null } | Fail;

export async function finishMock(sessionId: unknown): Promise<FinishMockResult> {
  const base = mockApiUrl();
  if (!base) return NO_API;
  if (typeof sessionId !== "number" || !Number.isSafeInteger(sessionId) || sessionId <= 0) return BAD;
  let finish: MockFinish;
  try {
    finish = await finishSession(base, sessionId);
  } catch (e) {
    return failure(e, "세션을 끝내지 못했습니다. 잠시 후 다시 시도하세요.");
  }
  const readiness = await getReadiness(base).catch((e: unknown) => {
    console.error(e);
    return null;
  });
  return { ok: true, finish, readiness };
}
