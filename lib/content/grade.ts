/**
 * 4지선다(mcq) 결정적 채점. Rust 서버 `server/src/attempts.rs` 와 같은 규칙·모양이다(docs/API.md §5):
 * 정답은 chosenIndex === answerIndex, 오답이면 FSRS 평점을 Again(1)으로 고정하도록 suggestedRating 1, 정답이면 3.
 * 파일 모드(STUDY_API_URL 없음)에서 서버 액션이 이 함수로 채점한다. 순수 함수라 테스트하기 쉽다.
 */

export type McqKey = {
  answerIndex: number;
  choiceCount: number;
  explanationMd: string;
};

export type McqGradeResult = {
  questionId: string;
  score: 0 | 1;
  maxScore: 1;
  verdict: "pass" | "fail";
  criteria: [];
  deductions: [];
  correct: boolean;
  chosenIndex: number;
  correctIndex: number;
  explanationMd: string;
  feedbackKo: string;
  suggestedRating: 1 | 3;
};

export function gradeMcq(
  questionId: string,
  key: McqKey,
  chosen: unknown,
): McqGradeResult | null {
  if (
    typeof chosen !== "number" ||
    !Number.isInteger(chosen) ||
    chosen < 0 ||
    chosen >= key.choiceCount
  )
    return null;
  const correct = chosen === key.answerIndex;
  return {
    questionId,
    score: correct ? 1 : 0,
    maxScore: 1,
    verdict: correct ? "pass" : "fail",
    criteria: [],
    deductions: [],
    correct,
    chosenIndex: chosen,
    correctIndex: key.answerIndex,
    explanationMd: key.explanationMd,
    feedbackKo: correct
      ? "정답입니다."
      : `오답입니다. 정답은 ${key.answerIndex + 1}번입니다.`,
    suggestedRating: correct ? 3 : 1,
  };
}

/** API 응답이 4지선다 채점 결과 모양인지 확인한다(모양이 다르면 화면에 쓰지 않는다). */
export function isMcqGradeResult(v: unknown): v is McqGradeResult {
  const r = v as Partial<McqGradeResult> | null;
  return (
    !!r &&
    typeof r.questionId === "string" &&
    typeof r.correct === "boolean" &&
    Number.isInteger(r.correctIndex) &&
    Number.isInteger(r.chosenIndex) &&
    typeof r.explanationMd === "string" &&
    (r.suggestedRating === 1 || r.suggestedRating === 3)
  );
}
