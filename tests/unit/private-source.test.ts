import { test } from "node:test";
import assert from "node:assert/strict";
import { placementError, sourceError } from "../../lib/content/private-source";

const past = { id: "eip-past", kind: "past-exam", license: "Third-Party-Private", reuse: "verbatim" };
const own = { id: "own", kind: "original", license: "Self-Owned", reuse: "verbatim" };
const open = { id: "eip-original", kind: "original", license: "CC-BY-4.0", reuse: "verbatim" };
const PE = { pastExam: { round: "2022-1" } };

test("source rules match the schema (past-exam ⇔ Third-Party-Private)", () => {
  for (const s of [past, own, open]) assert.equal(sourceError(s), null);
  // 기출 출처에 공개 라이선스를 달아 공개 content/ 로 빼내는 길
  assert.match(sourceError({ ...past, license: "CC-BY-4.0" }) ?? "", /needs license Third-Party-Private/);
  assert.match(sourceError({ ...past, reuse: "summary_link" }) ?? "", /reuse verbatim/);
  assert.match(sourceError({ ...open, license: "Third-Party-Private" }) ?? "", /past-exam only/);
  assert.match(sourceError({ ...own, kind: "blog" }) ?? "", /original only/);
});

test("private licenses live only in the overlay", () => {
  assert.equal(placementError("p", true, past, PE), null);
  assert.equal(placementError("p", true, own, {}), null);
  assert.equal(placementError("c", false, open, {}), null);
  assert.equal(
    placementError("c", false, past, PE),
    "c: Third-Party-Private source eip-past must not be used in public content/"
  );
  assert.equal(
    placementError("p", true, open, {}),
    "p: private overlay cards must cite a Self-Owned or Third-Party-Private source"
  );
});

test("pastExam goes with a past-exam source", () => {
  assert.equal(placementError("p", true, past, {}), "p: past-exam source and pastExam go together");
  assert.equal(placementError("p", true, own, PE), "p: past-exam source and pastExam go together");
});
