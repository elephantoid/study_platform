import { connection } from "next/server";
import { RoleDashboardView } from "@/components/dashboard/role-dashboard-view";
import { getDashboard } from "@/lib/content/load";
import { DEMO_REVIEW_QUEUE } from "@/lib/demo/review-queue";
import { dueTodayForRole, reviewApiUrl } from "@/lib/review/api";

// 컨테이너 HEALTHCHECK 가 `/` 의 2xx 를 보므로 redirect 대신 기본 직무 대시보드를 그린다.
// 복습 모드(STUDY_API_URL)는 런타임 env 라 요청 때 그린다. 복습 수는 API 가 죽으면 0 으로 두고 던지지 않아 200 이다.
export default async function HomePage() {
  await connection();
  const dueToday = await dueTodayForRole("agent");
  const dashboard = getDashboard("agent");
  return (
    <RoleDashboardView
      dashboard={dueToday === undefined ? dashboard : { ...dashboard, dueCount: dueToday }}
      demoDueCount={DEMO_REVIEW_QUEUE.items.length}
      reviewLive={Boolean(reviewApiUrl())}
    />
  );
}
