import { notFound } from "next/navigation";
import { EipDashboardView, type EipSubject } from "@/components/dashboard/eip-dashboard-view";
import { RoleDashboardView } from "@/components/dashboard/role-dashboard-view";
import { getDashboard, listCards, listTopics } from "@/lib/content/load";
import { ROLE_IDS, type RoleId } from "@/lib/content/types";
import { DEMO_REVIEW_QUEUE } from "@/lib/demo/review-queue";
import { EIP_EXAM } from "@/lib/eip/exam";

// 없는 직무는 404. 다른 직무 대시보드로 대신 보여 주지 않는다.
export const dynamicParams = false;

export function generateStaticParams() {
  return ROLE_IDS.map((roleId) => ({ roleId }));
}

/** 시험 트랙(eip): 과목(과락 단위) → 주요항목. 토픽 트리와 카드는 content/ 에서 만든다 (대시보드 API 는 아직 없다). */
function eipSubjects(): EipSubject[] {
  const topics = listTopics();
  const cards = listCards().filter((c) => c.roles.includes("eip"));
  return topics
    .filter((t) => t.parentId === EIP_EXAM.root)
    .map((s) => {
      const items = topics.filter((t) => t.parentId === s.id);
      const ids = new Set([s.id, ...items.map((t) => t.id)]);
      return {
        id: s.id,
        name: s.name,
        concept: s.cardCounts.concept,
        mcqIds: cards.filter((c) => c.type === "mcq" && ids.has(c.topicId)).map((c) => c.id),
        items: items.map((t) => ({ id: t.id, name: t.name, concept: t.cardCounts.concept, quiz: t.cardCounts.quiz })),
      };
    });
}

export default async function RolePage({ params }: { params: Promise<{ roleId: string }> }) {
  const { roleId } = await params;
  if (!ROLE_IDS.includes(roleId as RoleId)) notFound();
  if (roleId === "eip") return <EipDashboardView subjects={eipSubjects()} />;
  return <RoleDashboardView dashboard={getDashboard(roleId as RoleId)} demoDueCount={DEMO_REVIEW_QUEUE.items.length} />;
}
