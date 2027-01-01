import { NextResponse, type NextRequest } from "next/server";
import { isAllowedHost, parseAllowedHosts } from "@/lib/security/allowed-host";

/**
 * Host 허용 목록 (DNS rebinding, docs/AI_INTERVIEWER.md §4 T2). 허용 목록 밖 Host 는 400.
 * 다른 이름으로 열려면 STUDY_ALLOWED_HOSTS 에 넣는다 (docs/SELF_HOSTING.md).
 */
const EXTRA = parseAllowedHosts(process.env.STUDY_ALLOWED_HOSTS);

export function proxy(request: NextRequest) {
  if (isAllowedHost(request.headers.get("host"), EXTRA)) return NextResponse.next();
  return new NextResponse("Bad Request: host not allowed (STUDY_ALLOWED_HOSTS)", {
    status: 400,
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
}

export const config = {
  // 정적 파일도 포함한다: rebinding 으로 읽을 수 있는 것을 남기지 않는다.
  matcher: "/:path*",
};
