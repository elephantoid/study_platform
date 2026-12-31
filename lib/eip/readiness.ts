/**
 * 합격 준비도(순수 함수). 모의고사 결과 기록으로 "준비 완료"를 판정한다.
 *
 * 규칙(주인 과제 D, 2026-12-31): 최근 모의고사 3회가 연속으로 모두 평균 70점 이상이고, 그 3회 모두
 * 모든 과목이 50점 이상이면 준비 완료. 실제 합격선(매 과목 40, 평균 60; 국가기술자격법 시행령 제20조 제2항)에
 * 여유를 둔 기준이다. 공식 구성(과목 수 × 과목당 문항 수)이고 모든 문항에 답한 회차만 센다(scoreMock 의
 * status 가 incomplete 가 아닌 회차). "3회 평균의 평균"이 아니라 회차마다 따로 본다: 한 번 크게 잘 본
 * 점수가 다른 회차의 미달을 가리지 않게 하려는 것이다.
 */

export type MockResult = {
  at: string;
  seed: number;
  /** scoreMock 의 status */
  status: "pass" | "fail" | "incomplete";
  average: number;
  subjects: { id: string; name: string; score: number }[];
};

export const READINESS_RULE = { window: 3, minAverage: 70, minSubject: 50 } as const;
export type ReadinessRule = { window: number; minAverage: number; minSubject: number };

export type Readiness = {
  ready: boolean;
  /** 판정에 쓴 최근 회차(오래된 것부터) */
  recent: MockResult[];
  /** 회차마다 기준을 넘었는가 (recent 와 같은 순서) */
  meets: boolean[];
  /** 사람이 읽는 이유 */
  reason: string;
};

export function meetsRule(r: MockResult, rule: ReadinessRule = READINESS_RULE): boolean {
  return r.average >= rule.minAverage && r.subjects.length > 0 && r.subjects.every((s) => s.score >= rule.minSubject);
}

export function readiness(results: MockResult[], rule: ReadinessRule = READINESS_RULE): Readiness {
  const counted = results.filter((r) => r.status !== "incomplete").sort((a, b) => (a.at < b.at ? -1 : a.at > b.at ? 1 : 0));
  const recent = counted.slice(-rule.window);
  const meets = recent.map((r) => meetsRule(r, rule));
  const ready = recent.length === rule.window && meets.every(Boolean);
  const lacking = rule.window - recent.length;
  const reason = ready
    ? `최근 ${rule.window}회 모두 평균 ${rule.minAverage}점 이상, 전 과목 ${rule.minSubject}점 이상입니다.`
    : lacking > 0
      ? `완료한 모의고사가 ${recent.length}회입니다. 최근 ${rule.window}회가 필요합니다(${lacking}회 더).`
      : `최근 ${rule.window}회 중 ${meets.filter((m) => !m).length}회가 기준(평균 ${rule.minAverage}점, 전 과목 ${rule.minSubject}점)에 못 미칩니다.`;
  return { ready, recent, meets, reason };
}
