# 컨테이너·k8s 타깃. Makefile 에 `-include mk/container.mk` 로 붙이거나
# `make -f mk/container.mk <target>` 으로 단독 실행한다 (레포 루트에서).

IMAGE_TAG   ?= local
WEB_IMAGE   := ghcr.io/elephantoid/study_platform-web
PIPE_IMAGE  := ghcr.io/elephantoid/study_platform-pipeline
K8S_OVERLAY ?= local
K8S_NS      := study-platform
KUBE_CONTEXT ?= $(shell kubectl config current-context 2>/dev/null)
# 실수로 원격 클러스터를 건드리지 않도록 로컬 컨텍스트만 허용한다.
K8S_LOCAL_CONTEXTS := kind-% minikube docker-desktop rancher-desktop

export IMAGE_TAG
export REVISION ?= $(shell git rev-parse --short HEAD 2>/dev/null)

.PHONY: docker-build docker-build-web docker-build-server docker-build-pipeline docker-up docker-down docker-logs \
        docker-health redeploy redeploy-backup k8s-render k8s-validate k8s-apply-local k8s-delete-local k8s-guard-local

docker-build: docker-build-web docker-build-server docker-build-pipeline ## web, server, pipeline 이미지 빌드 (push 안 함)

docker-build-web:
	@test -f package.json || { echo "package.json 이 없다: 앱 브랜치(feat/ui-ag)가 아직 합쳐지지 않았다"; exit 1; }
	docker compose build web

docker-build-server:
	docker compose build server

docker-build-pipeline:
	@test -f pipeline/pyproject.toml || { echo "pipeline/pyproject.toml 이 없다: pipeline 브랜치가 아직 합쳐지지 않았다"; exit 1; }
	docker compose build pipeline

docker-up: ## web·server 를 빌드하고 healthy 가 될 때까지 기다린다
	docker compose up -d --build --wait web server

docker-down: ## 컨테이너와 네트워크만 정리 (이미지·호스트 데이터는 남는다)
	docker compose down

docker-logs:
	docker compose logs -f --tail=100 web server

docker-health:
	@docker compose ps web server --format '{{.Name}} {{.State}} {{.Health}}'

# 재배포 (docs/SELF_HOSTING.md 「업데이트와 정리」). main 체크아웃에서 실행한다.
# main 최신화(ff-only) → 복습 기록 백업 → 지금 이미지를 :prev 로 태그 → 빌드·기동 → 확인.
# 볼륨은 지우지 않는다 (down -v 없음). 되돌리기: IMAGE_TAG=prev docker compose up -d --no-build
BACKUP_DIR ?= $(HOME)/backups/study_platform
WEB_URL    ?= http://127.0.0.1:$(or $(WEB_PORT),8090)
SERVER_URL ?= http://127.0.0.1:$(or $(SERVER_PORT),8091)

redeploy: ## main 최신화 + 백업 + 빌드·기동(--wait) + 확인. 볼륨은 유지
	@test "$$(git branch --show-current)" = main || { echo "main 체크아웃에서만 실행한다 (지금: $$(git branch --show-current))"; exit 1; }
	@git diff --quiet && git diff --cached --quiet || { echo "커밋 안 된 변경이 있다. 정리한 뒤 다시"; exit 1; }
	git fetch origin main
	git merge --ff-only origin/main
	@$(MAKE) --no-print-directory redeploy-backup
	@for s in web server; do \
	  docker image inspect ghcr.io/elephantoid/study_platform-$$s:local >/dev/null 2>&1 && \
	  docker tag ghcr.io/elephantoid/study_platform-$$s:local ghcr.io/elephantoid/study_platform-$$s:prev; \
	done; true
	REVISION=$$(git rev-parse --short HEAD) docker compose up -d --build --wait web server
	@curl -fsS $(SERVER_URL)/api/health && echo
	@curl -fsS -o /dev/null -w 'web / %{http_code}\n' $(WEB_URL)/
	@curl -fsS $(SERVER_URL)/api/review/stats | grep -o '"tracked":[0-9]*,"totalReviews":[0-9]*'

# server 를 잠깐 멈추고 /data 를 디렉터리째 복사한다 (WAL 포함, SELF_HOSTING.md 「백업」). server 가 없으면 건너뛴다.
redeploy-backup: ## 복습 기록(/data)을 BACKUP_DIR 에 시각별 디렉터리로 백업
	@if [ -z "$$(docker compose ps -aq server)" ]; then echo "server 컨테이너가 없다: 백업 건너뜀"; exit 0; fi; \
	dest="$(BACKUP_DIR)/study-data-$$(date +%Y%m%d-%H%M%S)"; \
	mkdir -p "$(BACKUP_DIR)" && chmod 700 "$(BACKUP_DIR)" && \
	docker compose stop server && \
	( docker compose cp server:/data "$$dest"; rc=$$?; docker compose start server; exit $$rc ) && \
	echo "백업: $$dest"

k8s-render:
	kubectl kustomize k8s/overlays/$(K8S_OVERLAY)

k8s-validate: ## 클러스터를 바꾸지 않고 매니페스트만 검증
	kubectl kustomize k8s/overlays/$(K8S_OVERLAY) | kubectl --context '$(KUBE_CONTEXT)' apply --dry-run=client -f -

k8s-guard-local:
	$(if $(filter $(K8S_LOCAL_CONTEXTS),$(KUBE_CONTEXT)),,$(error 로컬 컨텍스트가 아니다: '$(KUBE_CONTEXT)' (허용: $(K8S_LOCAL_CONTEXTS))))
	@echo "context: $(KUBE_CONTEXT)  overlay: $(K8S_OVERLAY)"

k8s-apply-local: k8s-guard-local ## 로컬 클러스터에 배포
	kubectl --context '$(KUBE_CONTEXT)' apply -k k8s/overlays/$(K8S_OVERLAY)
	kubectl --context '$(KUBE_CONTEXT)' -n $(K8S_NS) rollout status deploy/study-platform-web --timeout=120s
	kubectl --context '$(KUBE_CONTEXT)' -n $(K8S_NS) rollout status deploy/study-platform-server --timeout=120s

# 네임스페이스, PVC, Secret 은 일부러 남긴다.
k8s-delete-local: k8s-guard-local ## 앱 리소스만 삭제
	kubectl --context '$(KUBE_CONTEXT)' -n $(K8S_NS) delete deployment,service,configmap,ingress \
	  -l app.kubernetes.io/part-of=study-platform --ignore-not-found
