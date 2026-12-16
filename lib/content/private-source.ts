/**
 * 비공개 오버레이 배치 규칙 (CONTRACT §3.4 Self-Owned, §3.5 기출). 웹 로더는 JSON Schema 를 돌리지 않으므로
 * 스키마의 출처 제약(past-exam ⇔ Third-Party-Private)도 여기서 다시 검사한다. 서버 loader.rs·ingest check 와 같은 규칙이다.
 */
export const SELF_OWNED = "Self-Owned";
export const PAST_EXAM_LICENSE = "Third-Party-Private";
export const PRIVATE_LICENSES: readonly string[] = [SELF_OWNED, PAST_EXAM_LICENSE];

export type SourceRule = { id: string; kind?: string; license: string; reuse?: string };

/** 출처 자체의 모순. 기출 출처가 공개 라이선스를 달고 공개 content/ 로 새는 길을 막는다. */
export function sourceError(s: SourceRule): string | null {
  const past = s.kind === "past-exam";
  const thirdParty = s.license === PAST_EXAM_LICENSE;
  if (past && (!thirdParty || s.reuse !== "verbatim"))
    return `source ${s.id}: kind past-exam needs license ${PAST_EXAM_LICENSE} and reuse verbatim`;
  if (thirdParty && !past) return `source ${s.id}: license ${PAST_EXAM_LICENSE} is for kind past-exam only`;
  if (s.license === SELF_OWNED && s.kind !== "original") return `source ${s.id}: license ${SELF_OWNED} is for kind original only`;
  return null;
}

/** 카드 하나의 배치 오류. `priv` = 비공개 오버레이에서 읽은 카드. */
export function placementError(file: string, priv: boolean, source: SourceRule, front: Record<string, unknown>): string | null {
  if (priv !== PRIVATE_LICENSES.includes(source.license))
    return priv
      ? `${file}: private overlay cards must cite a ${PRIVATE_LICENSES.join(" or ")} source`
      : `${file}: ${source.license} source ${source.id} must not be used in public content/`;
  // 기출 카드는 문항별 출처 기록(pastExam)과 함께 간다. 출처별 정답 비교는 서버 로더·ingest check 가 한다.
  if ((source.license === PAST_EXAM_LICENSE) !== (front.pastExam !== undefined))
    return `${file}: past-exam source and pastExam go together`;
  return null;
}
