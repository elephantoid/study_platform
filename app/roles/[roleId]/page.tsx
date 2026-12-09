import { notFound } from "next/navigation";
import { connection } from "next/server";
import { EipDashboardView, type EipSubject } from "@/components/dashboard/eip-dashboard-view";
import { RoleDashboardView } from "@/components/dashboard/role-dashboard-view";
import { examSpecForTrack } from "@/lib/content/exam";
import { getDashboard } from "@/lib/content/load";
import { listCards, listTopics } from "@/lib/content/source";
import { EXAM_TRACKS, ROLE_IDS, type ExamSpec, type RoleId } from "@/lib/content/types";
import { DEMO_REVIEW_QUEUE } from "@/lib/demo/review-queue";
import { dueTodayForRole, reviewApiUrl } from "@/lib/review/api";

// 없는 직무는 404. 다른 직무 대시보드로 대신 보여 주지 않는다.
export const dynamicParams = false;

export function generateStaticParams() {
  return ROLE_IDS.map((roleId) => ({ roleId }));
}

/** 시험 트랙: 과목(과락 단위) → 주요항목. 카드·토픽은 source.ts(파일 모드 content/, API 모드 Rust 서버)에서 읽는다. */
async function examSubjects(track: RoleId, spec: ExamSpec): Promise<EipSubject[]> {
  const [topics, all] = await Promise.all([listTopics(), listCards()]);
  const cards = all.filter((c) => c.roles.includes(track));
  return topics
    .filter((t) => t.parentId === spec.rootTopic)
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
  // 요청 때 읽는다: 카드 수(API 모드)와 복습 모드(STUDY_API_URL)가 런타임 값이다.
  await connection();
  const { roleId } = await params;
  if (!ROLE_IDS.includes(roleId as RoleId)) notFound();
  const role = roleId as RoleId;
  if (EXAM_TRACKS.includes(role)) {
    const spec = examSpecForTrack(role);
    if (!spec) notFound();
    return <EipDashboardView track={role} spec={spec} subjects={await examSubjects(role, spec)} />;
  }
  const dueToday = await dueTodayForRole(role);
  const dashboard = getDashboard(role);
  return (
    <RoleDashboardView
      dashboard={dueToday === undefined ? dashboard : { ...dashboard, dueCount: dueToday }}
      demoDueCount={DEMO_REVIEW_QUEUE.items.length}
      reviewLive={Boolean(reviewApiUrl())}
    />
  );
}
