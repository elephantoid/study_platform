import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  reactStrictMode: true,
  experimental: {
    serverActions: {
      // 발표 녹음(C2): 서버 상한 12 MiB + FormData 머리. 다른 Action 은 각자 더 작은 상한을 검사한다
      // (답 8 KB, 그림 900 KB). docs/AI_INTERVIEWER.md §8 "공용 파일".
      bodySizeLimit: "13mb",
    },
    // proxy.ts(Host 허용 목록)가 모든 경로에 걸린다. Next 는 proxy 용으로 본문을 복제할 때 이 상한(기본 10 MB)에서
    // 자른다 (next/dist/server/body-streams.js). 이 버전 실측에서는 상한 없이도 11 MB 녹음이 그대로 도착했지만
    // (e2e "11 MB 녹음도 잘리지 않고"), 그 코드 경로가 남아 있으므로 Action 상한과 맞춰 둔다 (Codex C2 리뷰).
    proxyClientMaxBodySize: "13mb",
  },
};

export default nextConfig;
