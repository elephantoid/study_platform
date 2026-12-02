import { connection } from "next/server";
import { MockExam, type MockQuestion } from "@/components/eip/mock-exam";
import { getCard, listCards, listTopics } from "@/lib/content/source";
import { notFound } from "next/navigation";
import { examSpecForTrack } from "@/lib/content/exam";
import { pickQuestions, type MockSubject } from "@/lib/eip/mock";

export const metadata = { title: "모의고사 — AI Tech Study Platform" };

/**
 * 모의고사: 과목마다 4지선다 20문항을 무작위로 뽑는다(seed 로 재현 가능). 정답·해설은 제출 뒤 채점 응답으로만 온다.
 * 요청 때 읽는다(파일 모드는 content/, API 모드는 Rust 서버).
 */
export default async function MockPage({ searchParams }: { searchParams: Promise<{ seed?: string }> }) {
  await connection();
  const sp = await searchParams;
  const parsed = Number.parseInt(sp.seed ?? "", 10);
  // seed 가 없으면 요청마다 새 시험지를 낸다(동적 렌더링이라 요청 때 한 번 계산한다).
  // eslint-disable-next-line react-hooks/purity
  const seed = Number.isFinite(parsed) && parsed > 0 ? parsed % 2_147_483_647 : Math.floor(Math.random() * 1_000_000) + 1;

  const spec = examSpecForTrack("eip");
  if (!spec) notFound();
  const [topics, cards] = await Promise.all([listTopics(), listCards()]);
  const parent = new Map(topics.map((t) => [t.id, t.parentId]));
  const subjectOf = (topicId: string) => {
    for (let t: string | undefined = topicId; t; t = parent.get(t)) if (parent.get(t) === spec.rootTopic) return t;
    return undefined;
  };
  const pool: MockSubject[] = topics
    .filter((t) => t.parentId === spec.rootTopic)
    .map((s) => ({
      id: s.id,
      name: s.name,
      questionIds: cards.filter((c) => c.type === "mcq" && c.roles.includes(spec.track) && subjectOf(c.topicId) === s.id).map((c) => c.id),
    }));
  const paper = pickQuestions(pool, seed, spec.questionsPerSubject);
  const questions: MockQuestion[] = (
    await Promise.all(
      paper.flatMap((s) =>
        s.questionIds.map(async (id) => {
          const card = await getCard(id);
          return card?.choices ? [{ id, subjectId: s.id, promptMd: card.promptMd, choices: card.choices, conceptId: card.reviewTarget.cardId }] : [];
        })
      )
    )
  ).flat();
  const shown = paper.map((s) => ({ ...s, questionIds: s.questionIds.filter((id) => questions.some((q) => q.id === id)) }));
  return <MockExam key={seed} seed={seed} spec={spec} subjects={shown} questions={questions} />;
}
