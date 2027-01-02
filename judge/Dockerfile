# 손코딩 판정 (docs/AI_INTERVIEWER.md §5.4 B2). 표준 라이브러리만 쓴다. compose 의 judge 서비스:
# network_mode none, read_only, tmpfs /tmp, cap_drop ALL, no-new-privileges, pids_limit, mem_limit.
# server(distroless nonroot)와 같은 uid 65532 라 0600 소켓을 둘이만 쓴다.
FROM python:3.12.16-slim-bookworm@sha256:44cf1793efa7c7a476bb0f2cff81443f4a072c90c1cb127e2924933daa3e8c64
ARG REVISION=unknown
LABEL org.opencontainers.image.revision=$REVISION
COPY --chmod=0555 judge/judge.py judge/child.py /app/
COPY --chmod=0555 judge/tests/ /app/tests/
# 소켓 디렉터리. 비어 있는 이름 있는 볼륨은 처음 붙을 때 이 소유자를 물려받는다.
RUN mkdir -p /run/judge && chown 65532:65532 /run/judge && chmod 0700 /run/judge
USER 65532:65532
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1
HEALTHCHECK --interval=30s --timeout=3s CMD ["python3", "-c", "import socket; s = socket.socket(socket.AF_UNIX); s.connect('/run/judge/judge.sock')"]
ENTRYPOINT ["python3", "-I", "/app/judge.py", "--socket", "/run/judge/judge.sock", "--reap-all"]
