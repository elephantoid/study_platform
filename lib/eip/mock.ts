import type { ExamSpec } from "@/lib/content/types";

/**
 * 모의고사 규칙(순수 함수). 시험 구조는 manifest examSpec 을 인자로 받는다(과목 수·문항 수·과락·합격 비율).
 * 화면(components/eip/mock-exam.tsx)과 단위 테스트(tests/unit/mock.test.ts)가 함께 쓴다.
 */

export type MockSubject = { id: string; name: string; questionIds: string[] };

/** 재현 가능한 의사난수(mulberry32). 같은 seed 면 같은 시험지가 나온다. */
export function rng(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** 과목마다 최대 n 문항을 겹치지 않게 뽑는다(Fisher–Yates). 문항이 n 보다 적으면 있는 만큼만. */
export function pickQuestions(pool: MockSubject[], seed: number, n: number): MockSubject[] {
  const next = rng(seed);
  return pool.map((s) => {
    const ids = [...s.questionIds].sort();
    for (let i = ids.length - 1; i > 0; i--) {
      const j = Math.floor(next() * (i + 1));
      [ids[i], ids[j]] = [ids[j], ids[i]];
    }
    return { ...s, questionIds: ids.slice(0, n) };
  });
}

export type SubjectScore = {
  id: string;
  name: string;
  total: number;
  correct: number;
  /** 100점 만점 환산 (문항 수가 20 이 아니어도 비율로 계산한다) */
  score: number;
  failed: boolean;
};

export type MockVerdict = {
  subjects: SubjectScore[];
  average: number;
  /** 4과목 모두 20문항이 출제되어 실제 시험과 같은 조건인가 */
  official: boolean;
  /** 답하지 않은 문항 수 */
  unanswered: number;
  /**
   * 시험지가 공식 구성(과목 수 × 과목당 문항 수)이고 모든 문항에 답했을 때만 pass/fail 을 낸다.
   * 그 밖에는 incomplete: 점수·과목별 과락 표시는 보여 주되 합격/불합격이라고 말하지 않는다.
   */
  status: "pass" | "fail" | "incomplete";
  passed: boolean;
  reason: string;
};

export function scoreMock(spec: ExamSpec, subjects: MockSubject[], correctIds: Set<string>, answeredIds: Set<string>): MockVerdict {
  const rows: SubjectScore[] = subjects.map((s) => {
    const total = s.questionIds.length;
    const correct = s.questionIds.filter((id) => correctIds.has(id)).length;
    const score = total ? Math.round((correct / total) * 1000) / 10 : 0;
    return { id: s.id, name: s.name, total, correct, score, failed: total > 0 && score < spec.subjectPassRatio * 100 };
  });
  const taken = rows.filter((r) => r.total > 0);
  const average = taken.length ? Math.round((taken.reduce((a, r) => a + r.score, 0) / taken.length) * 10) / 10 : 0;
  const official = rows.length === spec.subjects && rows.every((r) => r.total === spec.questionsPerSubject);
  const failedSubjects = taken.filter((r) => r.failed);
  const unanswered = subjects.reduce((n, s) => n + s.questionIds.filter((id) => !answeredIds.has(id)).length, 0);
  const meets = taken.length > 0 && failedSubjects.length === 0 && average >= spec.averagePassRatio * 100;
  const status = !official || unanswered > 0 ? "incomplete" : meets ? "pass" : "fail";
  const missing = [
    !official && `출제 문항이 실제 시험(${spec.subjects}과목 × ${spec.questionsPerSubject}문항)보다 적습니다`,
    unanswered > 0 && `답하지 않은 문항이 ${unanswered}개입니다`,
  ].filter(Boolean);
  const scored = failedSubjects.length
    ? `과락: ${failedSubjects.map((r) => r.name).join(", ")} (${Math.round(spec.subjectPassRatio * 100)}점 미만)`
    : average < spec.averagePassRatio * 100
      ? `평균 ${average}점으로 ${Math.round(spec.averagePassRatio * 100)}점에 못 미칩니다`
      : `모든 과목 ${Math.round(spec.subjectPassRatio * 100)}점 이상, 평균 ${average}점`;
  const reason = status === "incomplete" ? `판정하지 않습니다: ${missing.join(", ")}. 참고로 지금 점수는 ${scored}.` : scored;
  return { subjects: rows, average, official, unanswered, status, passed: status === "pass", reason };
}

/** 남은 시간 표시 (mm:ss, 1시간 이상이면 h:mm:ss) */
export function formatRemaining(ms: number): string {
  const s = Math.max(0, Math.ceil(ms / 1000));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(sec).padStart(2, "0");
  return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}
