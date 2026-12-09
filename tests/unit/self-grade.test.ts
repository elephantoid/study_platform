import { test } from "node:test";
import assert from "node:assert/strict";
import { selfGrade, toOpenRubric, type OpenRubric } from "../../lib/content/self-grade";

const R: OpenRubric = {
  mustHave: ["A", "B"],
  criteria: [
    { id: "c1", desc: "x", points: 3 },
    { id: "c2", desc: "y", points: 3 },
    { id: "c3", desc: "z", points: 2 },
    { id: "c4", desc: "w", points: 2 },
  ],
  deductions: [{ desc: "d", points: -2 }],
};
const marks = (c: string[], d: number[] = [], m: number[] = [0, 1]) => ({ criteria: new Set(c), deductions: new Set(d), mustHave: new Set(m) });

test("아무것도 표시하지 않으면 0점 fail, Again 제안 (점수를 지어내지 않는다)", () => {
  const g = selfGrade(R, marks([], [], []));
  assert.deepEqual([g.score, g.maxScore, g.verdict, g.suggestedRating], [0, 10, "fail", 1]);
  assert.deepEqual(g.mustHaveMissing, ["A", "B"]);
});

test("verdict 경계값", () => {
  assert.equal(selfGrade(R, marks(["c1", "c2", "c3"])).score, 8);
  assert.equal(selfGrade(R, marks(["c1", "c2", "c3"])).verdict, "pass");
  assert.equal(selfGrade(R, marks(["c1", "c3", "c4"])).verdict, "pass"); // 7
  assert.equal(selfGrade(R, marks(["c1", "c2"])).verdict, "partial"); // 6
  assert.equal(selfGrade(R, marks(["c3", "c4"])).verdict, "partial"); // 4
  assert.equal(selfGrade(R, marks(["c1"])).verdict, "fail"); // 3
});

test("감점은 rubric 값 그대로, 총점은 0 아래로 내려가지 않는다", () => {
  assert.equal(selfGrade(R, marks(["c1", "c2", "c3", "c4"], [0])).score, 8);
  assert.equal(selfGrade(R, marks([], [0])).score, 0);
});

test("mustHave 가 빠지면 최대 partial, Hard 제안", () => {
  const g = selfGrade(R, marks(["c1", "c2", "c3", "c4"], [], [0]));
  assert.equal(g.score, 10);
  assert.equal(g.verdict, "partial");
  assert.equal(g.suggestedRating, 2);
  assert.deepEqual(g.mustHaveMissing, ["B"]);
});

test("toOpenRubric: 모양이 다르면 null", () => {
  assert.equal(toOpenRubric(null), null);
  assert.equal(toOpenRubric({ criteria: [] }), null);
  assert.equal(toOpenRubric({ criteria: [{ id: "c1", desc: "x" }] }), null);
  assert.deepEqual(toOpenRubric({ criteria: [{ id: "c1", desc: "x", points: 10 }], modelAnswerKo: "m" }), {
    mustHave: [],
    criteria: [{ id: "c1", desc: "x", points: 10 }],
    deductions: [],
  });
});
