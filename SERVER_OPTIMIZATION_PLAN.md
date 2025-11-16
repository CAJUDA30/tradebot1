# Server Optimization Strategy – KuCoin Trading Bot

## 1. Audit Summary

| Area | Findings | Action |
| --- | --- | --- |
| Disk usage | Root volume 6.8 GB @ 100%. Major consumers: `/opt/trading-bot/frontend` (~0.9 GB), `/opt/trading-bot/target` (~0.85 GB), developer toolchains under `/home/ubuntu/.rustup` (~1.3 GB) and `.cargo/.npm` (~0.4 GB). | Implement cache pruning and adjust deployment flow to avoid reinstalling dev dependencies on server. |
| Services | Numerous Ubuntu defaults enabled; only `trading-bot.service`, `docker`, `containerd`, `amazon-ssm-agent`, networking, and security services are required for bot operations. | Maintain explicit whitelist; flag any additional services for review. |
| Processes | Top memory consumers are Docker/dockerd, snapd, Amazon SSM agent, and the bot binary. | Acceptable; monitor docker usage and snapd footprint. |
| Legacy files | Multiple Markdown summaries remain under `/opt/trading-bot` consuming inodes (though small). | Archive or remove if no longer needed. |

## 2. Whitelist & Cleanup Procedures

### Approved Resources
- **Directories:** `/opt/trading-bot`, `/var/log/trading-bot`, `/etc/systemd/system/trading-bot.service`, `/var/lib/systemd`.
- **Services:** `trading-bot.service`, `docker.service`, `containerd.service`, `snap.amazon-ssm-agent.amazon-ssm-agent.service`, `unattended-upgrades.service`, `systemd-resolved.service`, `systemd-networkd.service`, `ufw.service`, `ssh.service`.
- **Datastores:** KuCoin API (remote), SQLite/Postgres instances configured in `.env`, Redis if enabled. No other DB collections should exist locally.

### Cleanup Workflow
1. **Run `sudo ./scripts/server_optimize.sh audit`**  
   Generates disk/service report and flags non-whitelisted resources.
2. **Evaluate flagged paths/services**, annotate whitelist if truly required.
3. **Execute `sudo ./scripts/server_optimize.sh cleanup`** to:
   - Remove `.next` cache and reinstall frontend deps with `npm ci --omit=dev`.
   - Prune Cargo artifacts (`cargo clean`) and wipe cached registries.
   - Vacuum logs older than 7 days.
4. **Manually remove legacy documentation** under `/opt/trading-bot` after confirming parity with GitHub.
5. **Optional:** relocate `~/.rustup` to secondary volume or remove unused toolchains via `rustup toolchain uninstall`.

## 3. Performance Monitoring

| Metric | Tooling | Notes |
| --- | --- | --- |
| Web/API latency | Prometheus scrape of `/metrics` + client dashboards; add histogram buckets for request latency. | Already exposed via backend. |
| Resource utilization | `scripts/server_optimize.sh benchmark` logs CPU/MEM/DISK snapshots to `/var/log/trading-bot/server_metrics.log`; integrate with CloudWatch/Nagios if needed. |
| Load testing | `k6` or `hey` CLI executed from CI runner before deploys to ensure P95 < 200 ms at target QPS. |
| Security scans | `lynis audit system --quick` weekly (cron) + `npm audit --omit=dev` and `cargo audit` in CI. |
| Startup time | Record `systemd-analyze blame | head` after each deploy to ensure service boot < 5s. |

## 4. Security Enhancements

1. **Automated scans:**  
   - Add cron entry `/etc/cron.weekly/trading-bot-security` invoking `lynis` and writing reports to `/var/log/trading-bot/security`.
   - Run `cargo audit`, `npm audit`, and `trivy fs .` in CI before merge.
2. **Access controls:**  
   - Restrict SSH (`/etc/ssh/sshd_config`: disable password auth, allowlist IPs).  
   - Configure `ufw`: allow 22, 8080, 3001; deny all else.  
   - Rotate AWS key pair quarterly.
3. **Encryption:**  
   - Store secrets in AWS SSM Parameter Store; load via `aws ssm get-parameter` during deploy.  
   - Enforce TLS for KuCoin/WebSocket traffic (already HTTPS); for internal APIs use stunnel or ALB with ACM certs if exposed publicly.
4. **Audit trails:**  
   - Leverage existing structured logs (`tracing_subscriber` JSON).  
   - Mirror `/var/log/trading-bot` to S3 bucket with lifecycle policies.  
   - Enable `systemd` audit (set `Audit=yes` in service file) to capture execs.

## 5. Maintenance & Documentation

| Task | Frequency | Owner | Procedure |
| --- | --- | --- | --- |
| Run `server_optimize.sh audit` | Weekly | DevOps | Review outputs, adjust whitelist. |
| Cleanup caches (`server_optimize.sh cleanup`) | After each deploy | DevOps | Ensures root volume < 60%. |
| Security scans (`server_optimize.sh harden`) | Weekly | Security/DevOps | Validates firewall + runs `lynis`. |
| Performance benchmark | Post-deploy | Release engineer | Append metrics to `/var/log/trading-bot/server_metrics.log` and Grafana dashboard. |
| Documentation refresh | Monthly | Tech Lead | Update this file with new resources, thresholds, and results. |

### Deliverables
- `scripts/server_optimize.sh` – automation entry point.
- `/var/log/trading-bot/server_metrics.log` – benchmark log.
- This `SERVER_OPTIMIZATION_PLAN.md` – living architecture doc.
- Future addition: `SERVER_WHITELIST.yml` if more granularity is needed.

## 6. Expected Outcomes
- **Disk usage:** reduce < 60% by pruning build artifacts each deploy.
- **Deploy speed:** install only production dependencies; bypass repeated `npm install`.
- **Security posture:** recurring scan reports, strict network ACLs, auditable deploy log.
- **Operational clarity:** single source of truth for approved resources and maintenance runbooks.

> NOTE: Run optimization scripts with `sudo` on the AWS host after reviewing flagged paths/services. Always snapshot EBS volume before initial cleanup to safeguard bot continuity.

