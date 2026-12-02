import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  reactStrictMode: true,
  // draft 미리보기 E2E(npm run build:e2e-preview)는 배포·기본 e2e 빌드(.next)를 덮지 않게 따로 빌드한다.
  distDir: process.env.NEXT_DIST_DIR || ".next",
};

export default nextConfig;
