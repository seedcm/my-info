#!/usr/bin/env bash
set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
MODE="dynamic"
if [ "$#" -gt 0 ]; then
    case "$1" in
        --static) MODE="static" ;;
        -h|--help)
            echo "Usage: scripts/privacy-scan.sh [--static] / 用法：scripts/privacy-scan.sh [--static]"
            exit 0
            ;;
        *) echo "unknown option: $1 / 未知选项: $1" >&2; exit 2 ;;
    esac
fi

FAIL=0

report() {
    label="$1"
    files="$2"
    if [ -n "$files" ]; then
        echo "privacy: $label / 隐私检查: $label"
        echo "$files" | sed 's/^/  /'
        FAIL=1
    fi
}

scan_fixed() {
    label="$1"
    value="$2"
    if [ -z "$value" ]; then
        return 0
    fi
    case "$value" in
        *[[:space:]]*) return 0 ;;
    esac
    files="$(grep -R -l -F -I --exclude-dir=.git --exclude-dir=target -- "$value" "$ROOT" 2>/dev/null | sed "s#^$ROOT/##" || true)"
    report "$label" "$files"
}

scan_regex() {
    label="$1"
    pattern="$2"
    files="$(grep -R -E -l -I --exclude-dir=.git --exclude-dir=target -- "$pattern" "$ROOT" 2>/dev/null | sed "s#^$ROOT/##" || true)"
    report "$label" "$files"
}

if command -v git >/dev/null 2>&1 && git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    bad="$(git -C "$ROOT" ls-files | grep -E '(^|/)(\.env|token\.txt|id_rsa|.*\.(pem|key|p12))$' || true)"
    report "tracked secret-like files" "$bad"
fi

scan_regex "private IPv4 ranges" '(^|[^0-9])(10\.[0-9]{1,3}\.|192\.168\.|172\.(1[6-9]|2[0-9]|3[01])\.)'
scan_regex "e-mail addresses" '[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}'

if [ "$MODE" = "dynamic" ]; then
    host="$(hostname 2>/dev/null || true)"
    case "$host" in
        ""|localhost|localhost.localdomain) ;;
        *) [ "${#host}" -ge 5 ] && scan_fixed "hostname" "$host" ;;
    esac

    user="$(id -un 2>/dev/null || true)"
    case "$user" in
        ""|root|user|runner|admin) ;;
        *)
            scan_fixed "home directory" "/home/$user"
            ;;
    esac

    home="${HOME:-}"
    if [ -n "$home" ] && [ "${#home}" -ge 6 ]; then
        scan_fixed "HOME path" "$home"
    fi

    email="$(git -C "$ROOT" config user.email 2>/dev/null || true)"
    scan_fixed "git e-mail" "$email"

    for field in product_serial board_serial chassis_serial product_uuid; do
        value="$(cat "/sys/class/dmi/id/$field" 2>/dev/null || true)"
        case "$value" in
            ""|None|"Default string"|"To be filled by O.E.M."|"Not Specified"|Unknown) continue ;;
        esac
        scan_fixed "DMI $field" "$value"
    done

    for path in /sys/block/*/device/serial; do
        [ -r "$path" ] || continue
        value="$(cat "$path" 2>/dev/null || true)"
        case "$value" in
            ""|None|Unknown) continue ;;
        esac
        scan_fixed "disk serial" "$value"
    done

    for path in /sys/class/net/*/address; do
        [ -r "$path" ] || continue
        value="$(cat "$path" 2>/dev/null || true)"
        case "$value" in
            ""|00:00:00:00:00:00|02:00:00:00:00:00) continue ;;
        esac
        scan_fixed "MAC address" "$value"
    done

    if command -v hostname >/dev/null 2>&1; then
        for value in $(hostname -I 2>/dev/null || true); do
            case "$value" in
                ""|127.0.0.1|::1) continue ;;
            esac
            scan_fixed "local IP" "$value"
        done
    fi
fi

if [ "$FAIL" -eq 0 ]; then
    echo "privacy scan passed ($MODE) / 隐私扫描通过（$MODE）"
else
    echo "privacy scan failed: remove or mask the values above / 隐私扫描失败：请删除或遮蔽上面的值" >&2
    exit 1
fi
