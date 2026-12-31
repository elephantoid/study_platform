import { connection } from "next/server";
import { notFound } from "next/navigation";
import { WeakStudy, type WeakCard } from "@/components/eip/weak-study";
import { examSpecs } from "@/lib/content/exam";
import { listCards, listTopics } from "@/lib/content/source";
import { cardDetails, detailNames } from "@/lib/eip/syllabus";

export const metadata = { title: "약점 학습 — AI Tech Study Platform" };

const DAY = 86_400_000;

/**
 * 정보처리기사 약점 학습: 합격 준비도, 약점 우선 연습(간격 반복), 세부항목별 정답률, 오답노트.
 * 풀이 기록은 브라우저에 있으므로 집계는 클라이언트가 하고, 여기서는 문항 목록과 세부항목 대응만 넘긴다.
 */
export default async function WeakPage() {
  await connection();
  const found = examSpecs().filter((e) => e.spec.track === "eip");
  if (!found.length) notFound();
  const { standard, spec } = found[found.length - 1];
  const [topics, cards] = await Promise.all([listTopics(), listCards()]);
  const parent = new Map(topics.map((t) => [t.id, t.parentId]));
  const subjectOf = (topicId: string) => {
    for (let t: string | undefined = topicId; t; t = parent.get(t)) if (parent.get(t) === spec.rootTopic) return t;
    return undefined;
  };
  const names = new Map(topics.map((t) => [t.id, t.name]));
  const details = cardDetails(standard);
  const bank: WeakCard[] = cards
    .filter((c) => c.type === "mcq" && c.roles.includes(spec.track))
    .map((c) => {
      const s = subjectOf(c.topicId);
      return { id: c.id, details: details[c.id] ?? [], subject: s ? (names.get(s) ?? s) : "", prompt: c.promptMd.replace(/\s+/g, " ").slice(0, 90) };
    });
  // 같은 날에는 같은 출제 순서(동률 섞기 seed). 요청 때 계산한다.
  // eslint-disable-next-line react-hooks/purity
  const seed = Math.floor(Date.now() / DAY);
  return <WeakStudy spec={spec} bank={bank} details={detailNames(standard)} seed={seed} />;
}
