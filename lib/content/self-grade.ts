/**
 * 서술형(open) 자가 채점. 모델 채점(GRADER.md, 서버)이 생기기 전까지 학습자가 rubric 을 보고 직접 표시한 것을
 * 서버 채점과 같은 규칙(GRADER.md §3)으로 합산한다. 점수를 지어내지 않는다: 표시하지 않은 항목은 0 점이다.
 * - 항목은 충족/미충족만 받는다(충족이면 그 항목 배점 전부).
 * - 감점은 rubric 에 있는 것만, rubric 값 그대로. 총점은 max(0, Σ).
 * - verdict: pass ≥ 7, partial 4–6, fail ≤ 3 (10점 만점 기준을 배점 합 비율로 적용). mustHave 하나라도 빠지면 최대 partial.
 * - FSRS 평점 제안: fail → Again(1), partial → Hard(2), pass → Good(3). 최종 평점은 학습자가 고른다.
 */

export type OpenRubric = {
  mustHave: string[];
  criteria: { id: string; desc: string; points: number }[];
  deductions: { desc: string; points: number }[];
};

export type SelfMarks = {
  criteria: ReadonlySet<string>; // 충족한 criterion id
  deductions: ReadonlySet<number>; // 해당하는 감점의 rubric 인덱스
  mustHave: ReadonlySet<number>; // 답에 넣은 mustHave 의 rubric 인덱스
};

export type SelfGrade = {
  score: number;
  maxScore: number;
  verdict: "pass" | "partial" | "fail";
  mustHaveMissing: string[];
  suggestedRating: 1 | 2 | 3;
};

export function selfGrade(rubric: OpenRubric, marks: SelfMarks): SelfGrade {
  const maxScore = rubric.criteria.reduce((s, c) => s + Math.max(0, c.points), 0);
  const awarded = rubric.criteria.reduce((s, c) => s + (marks.criteria.has(c.id) ? Math.max(0, c.points) : 0), 0);
  const deducted = rubric.deductions.reduce((s, d, i) => s + (marks.deductions.has(i) ? Math.min(0, d.points) : 0), 0);
  const score = Math.max(0, awarded + deducted);
  // 10점 만점 기준(7·4)을 배점 합에 비례시킨다. 현재 서술형은 모두 10점이라 그대로다.
  const ratio = maxScore > 0 ? (score / maxScore) * 10 : 0;
  let verdict: SelfGrade["verdict"] = ratio >= 7 ? "pass" : ratio >= 4 ? "partial" : "fail";
  const mustHaveMissing = rubric.mustHave.filter((_, i) => !marks.mustHave.has(i));
  if (verdict === "pass" && mustHaveMissing.length > 0) verdict = "partial";
  const suggestedRating = verdict === "pass" ? 3 : verdict === "partial" ? 2 : 1;
  return { score, maxScore, verdict, mustHaveMissing, suggestedRating };
}

/** frontmatter rubric 을 화면용 모양으로. 모양이 다르면 null (보여 주지 않는다). */
export function toOpenRubric(raw: unknown): OpenRubric | null {
  const r = raw as { mustHave?: unknown; criteria?: unknown; deductions?: unknown } | null;
  if (!r || !Array.isArray(r.criteria) || r.criteria.length === 0) return null;
  const criteria = r.criteria.flatMap((c: { id?: unknown; desc?: unknown; points?: unknown }) =>
    typeof c?.id === "string" && typeof c.desc === "string" && typeof c.points === "number" ? [{ id: c.id, desc: c.desc, points: c.points }] : []
  );
  if (criteria.length !== r.criteria.length) return null;
  const mustHave = Array.isArray(r.mustHave) ? r.mustHave.filter((m): m is string => typeof m === "string") : [];
  const deductions = Array.isArray(r.deductions)
    ? r.deductions.flatMap((d: { desc?: unknown; points?: unknown }) =>
        typeof d?.desc === "string" && typeof d.points === "number" ? [{ desc: d.desc, points: d.points }] : []
      )
    : [];
  return { mustHave, criteria, deductions };
}
