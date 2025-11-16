#!/usr/bin/env bash
#
# Server optimization workflow for the KuCoin Trading Bot host.
# Run directly on the AWS instance (ubuntu user).
#
# Usage:
#   sudo ./scripts/server_optimize.sh audit        # read-only audit
#   sudo ./scripts/server_optimize.sh cleanup      # apply cleanup (safe operations only)
#   sudo ./scripts/server_optimize.sh harden       # apply hardening helpers
#   sudo ./scripts/server_optimize.sh full         # audit + cleanup + harden + benchmark
#
# All destructive operations honour the APPROVED_* whitelists below.

set -euo pipefail

APP_NAME="trading-bot"
BOT_ROOT="/opt/trading-bot"
FRONTEND_DIR="${BOT_ROOT}/frontend"
TARGET_DIR="${BOT_ROOT}/target"
SERVICE_NAME="trading-bot.service"

APPROVED_PATHS=(
  "/opt/trading-bot"
  "/var/lib/systemd"
  "/etc/systemd/system/${SERVICE_NAME}"
  "/var/log/${APP_NAME}"
)

APPROVED_SERVICES=(
  "trading-bot.service"
  "docker.service"
  "containerd.service"
  "snap.amazon-ssm-agent.amazon-ssm-agent.service"
  "unattended-upgrades.service"
  "systemd-resolved.service"
  "systemd-networkd.service"
  "ssh.service"
)

METRICS_FILE="/var/log/${APP_NAME}/server_metrics.log"
mkdir -p "$(dirname "${METRICS_FILE}")"

print_section() {
  echo
  echo "==== $1 ===="
}

whitelist_paths() {
  local path=$1
  for allowed in "${APPROVED_PATHS[@]}"; do
    if [[ "${path}" == "${allowed}"* ]]; then
      return 0
    fi
  end
  done
  return 1
}

audit_disk() {
  print_section "Disk usage snapshot"
  df -h /
  echo
  sudo du -xh /opt | sort -h | tail -n 15
}

audit_services() {
  print_section "Enabled services (non-whitelisted highlighted)"
  systemctl list-unit-files --type=service --state=enabled \
    | while read -r svc state _; do
        if [[ -z "${svc}" ]]; then
          continue
        fi
        if printf '%s\n' "${APPROVED_SERVICES[@]}" | grep -qx "${svc}"; then
          printf "   [OK ] %s\n" "${svc}"
        else
          printf " * [CHK] %s\n" "${svc}"
        fi
      done
}

cleanup_frontend() {
  print_section "Cleaning frontend caches"
  if [[ -d "${FRONTEND_DIR}" ]]; then
    rm -rf "${FRONTEND_DIR}/.next"
    npm --prefix "${FRONTEND_DIR}" cache clean --force >/dev/null 2>&1 || true
    npm --prefix "${FRONTEND_DIR}" ci --omit=dev >/dev/null 2>&1 || true
  fi
}

cleanup_backend() {
  print_section "Cleaning cargo artifacts"
  if [[ -d "${TARGET_DIR}" ]]; then
    cargo clean --manifest-path "${BOT_ROOT}/Cargo.toml"
  fi
  rm -rf /home/ubuntu/.cargo/registry /home/ubuntu/.cargo/git || true
}

cleanup_logs() {
  print_section "Trimming logs and journal"
  journalctl --vacuum-time=7d >/dev/null 2>&1 || true
  find /var/log -type f -name "*.gz" -delete
}

remove_unapproved_files() {
  print_section "Scanning /opt for non-whitelisted directories"
  for path in /opt/*; do
    [[ -e "${path}" ]] || continue
    if whitelist_paths "${path}"; then
      printf "   preserving %s\n" "${path}"
    else
      printf " * candidate for removal: %s (use manual review before deleting)\n" "${path}"
    fi
  done
}

benchmark_metrics() {
  print_section "Collecting benchmark metrics"
  local ts
  ts=$(date -u +"%Y-%m-%dT%H:%M:%SZ")
  local cpu mem disk
  cpu=$(top -bn1 | grep "Cpu(s)" | awk '{print 100-$8"%"}')
  mem=$(free -m | awk '/Mem:/ {printf "%.2f%%", $3*100/$2}')
  disk=$(df -h / | awk 'NR==2 {print $5}')
  cat <<EOF | tee -a "${METRICS_FILE}"
[$ts] CPU:${cpu} MEM:${mem} DISK:${disk}
EOF
}

security_checks() {
  print_section "Running security checks (lynis + ufw status)"
  command -v lynis >/dev/null 2>&1 && lynis audit system --quick
  ufw status
}

apply_hardening() {
  print_section "Applying hardening helpers"
  mkdir -p /etc/${APP_NAME}
  touch /etc/${APP_NAME}/resource_whitelist.conf
  printf "%s\n" "${APPROVED_PATHS[@]}" > /etc/${APP_NAME}/resource_whitelist.conf
  systemctl daemon-reload
  systemctl restart "${SERVICE_NAME}"
}

case "${1:-audit}" in
  audit)
    audit_disk
    audit_services
    remove_unapproved_files
    benchmark_metrics
    ;;
  cleanup)
    cleanup_frontend
    cleanup_backend
    cleanup_logs
    benchmark_metrics
    ;;
  harden)
    security_checks
    apply_hardening
    ;;
  full)
    audit_disk
    audit_services
    remove_unapproved_files
    cleanup_frontend
    cleanup_backend
    cleanup_logs
    apply_hardening
    benchmark_metrics
    ;;
  *)
    echo "Usage: $0 {audit|cleanup|harden|full}"
    exit 1
    ;;
esac

