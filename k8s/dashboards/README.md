# 内网面板部署

此目录用于内网 agent 部署 Kuboard、Portainer、KubePi、k8m、K8s Admin。Kubevious Dashboard、Kubevious CLI、Radar 分别按其官方部署方式运行。Skooner 和 Headlamp 不在此部署范围。

部署机需安装 Docker、Docker Compose、kubectl、Helm，并确保当前 kubeconfig 指向目标集群。执行部署前，将 `kubectl config view --raw --flatten --minify` 的输出写入 `runtime/kubeconfig`，把其中的 `clusters[0].cluster.server` 改成容器可访问的 Kubernetes API 地址。不得把实际 kubeconfig 提交到 Git。

创建 `.env`，设置 `DASHBOARD_PASSWORD`、`ENCRYPTION_KEY`、`JWT_SECRET`。密码按需求设置为 `45472069`。`ENCRYPTION_KEY` 和 `JWT_SECRET` 各用 32 字节随机值。然后运行 `docker compose up -d`。

各产品首次启动后，使用其登录页或 API 初始化账号。Kuboard、KubePi、k8m、K8s Admin 和 Portainer 的管理员密码统一调整为 `45472069`。Portainer 首次初始化需读取容器日志中的 setup token。完成后以新密码重新登录验证。镜像仓库凭据单独配置，约定密码为 `Songo961029...`，由内网 agent 在部署环境中注入，不写入此仓库。

Kuboard、KubePi、K8s Admin 需将 `runtime/kubeconfig` 内容导入各自的集群管理入口。k8m 启动时读取挂载的 kubeconfig 并自动连接。Radar 使用该 kubeconfig 启动，可采用官方镜像 `ghcr.io/skyhook-io/radar`，将文件只读挂载到容器并设置 `KUBECONFIG`。Kubevious CLI 可使用 `kubevious/cli` 容器校验 YAML。Kubevious Dashboard 按官方 Helm Chart `kubevious/kubevious` 安装到目标集群。

验证每个产品显示目标集群及 Ready 节点，并检查重启后配置仍在。部署入口端口分别为 Kuboard 18000、Portainer 19443、KubePi 18082、k8m 13618、K8s Admin 18083。

## 离线镜像包

从本仓库 Release `dashboards-offline-2026-12-05` 下载全部 `*.tar.gz` 附件，放在部署机同一目录。部署机无需访问外部镜像仓库。执行：

```bash
for file in *.tar.gz; do gzip -dc "$file" | docker load; done
docker compose -f compose.yaml --env-file .env up -d --pull never
```

`core-a`、`core-b`、`core-c` 包含 Docker Compose 与 Radar、Kubevious CLI 使用的镜像。`kubevious-a`、`kubevious-b` 包含 Kubevious Dashboard Helm Chart 使用的镜像。先运行 `sha256sum -c SHA256SUMS` 校验下载文件。Kubevious Dashboard 部署时将镜像导入集群各节点的容器运行时，再执行 Helm 安装。Docker Desktop 的 kind 节点可用 `gzip -dc 文件名 | docker exec -i desktop-control-plane ctr -n k8s.io images import -`。其他集群由内网 agent 按节点运行时调整导入命令。
