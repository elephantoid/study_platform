/** 정보처리기사 필기 시험 구조 (출제기준 2027.1.1~2029.12.31, docs/EIP_RESEARCH.md §1). */
export const EIP_EXAM = {
  root: "eip-written",
  questionsPerSubject: 20,
  subjects: 4,
  minutes: 120,
  /** 과목당 40점 이상 = 20문항 중 8문항 */
  subjectPassRatio: 0.4,
  /** 전 과목 평균 60점 이상 = 80문항 중 48문항 */
  averagePassRatio: 0.6,
} as const;

export const subjectPassCount = EIP_EXAM.questionsPerSubject * EIP_EXAM.subjectPassRatio; // 8
export const totalPassCount = EIP_EXAM.questionsPerSubject * EIP_EXAM.subjects * EIP_EXAM.averagePassRatio; // 48
