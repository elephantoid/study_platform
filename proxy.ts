import { NextResponse, type NextRequest } from "next/server";
import { isAllowedHost, parseAllowedHosts } from "@/lib/security/allowed-host";

/**
 * Host 허용 목록 (DNS rebinding, docs/AI_INTERVIEWER.md §4 T2). 허용 목록 밖 Host 는 400.
 * 다른 이름으로 열려면 STUDY_ALLOWED_HOSTS 에 넣는다 (docs/SELF_HOSTING.md).
 */
const EXTRA = parseAllowedHosts(process.env.STUDY_ALLOWED_HOSTS);

export function proxy(request: NextRequest) {
  // Next 의 Server Action Origin 검사는 X-Forwarded-Host 가 있으면 그것과 비교한다. 둘 다 허용 목록 안이어야 한다
  // (앞단 프록시가 Host 를 localhost 로 바꾸고 바깥 이름을 X-Forwarded-Host 로 넘기는 배치에서 어긋나지 않게).
  const forwarded = request.headers.get("x-forwarded-host");
  const forwardedOk = forwarded === null || forwarded.split(",").every((h) => isAllowedHost(h, EXTRA));
  if (forwardedOk && isAllowedHost(request.headers.get("host"), EXTRA)) return NextResponse.next();
  return new NextResponse("Bad Request: host not allowed (STUDY_ALLOWED_HOSTS)", {
    status: 400,
    headers: { "content-type": "text/plain; charset=utf-8" },
  });
}

export const config = {
  // 정적 파일도 포함한다: rebinding 으로 읽을 수 있는 것을 남기지 않는다.
  matcher: "/:path*",
};
