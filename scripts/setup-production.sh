#!/usr/bin/env bash

set -o errexit
set -o nounset
set -o pipefail

SCRIPT_DIR="$(dirname "$0")"
PROJECT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

usage() {
    echo "Usage: $0 <user>@<host> <deploy-dir>" >&2
    echo "Sets up <deploy-dir> (relative to the home directory) on a new server with .env." >&2
}

find_editor() {
    if [[ -n "${VISUAL:-${EDITOR:-}}" ]]; then
        echo "${VISUAL:-${EDITOR}}"
        return
    fi
    local editor
    for editor in vim vi nano; do
        if command -v "${editor}" >/dev/null; then
            echo "${editor}"
            return
        fi
    done
    echo "No editor found, set VISUAL or EDITOR" >&2
    exit 1
}

main() {
    if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
        usage
        exit 0
    fi
    if [[ $# -ne 2 ]]; then
        usage
        exit 1
    fi
    local target="$1"
    local deploy_dir="$2"

    if ! ssh "${target}" "test ! -e ${deploy_dir}"; then
        echo "${deploy_dir} already exists in the home of ${target}, aborting to not overwrite it" >&2
        exit 1
    fi

    env_file="$(mktemp "${PROJECT_DIR}/.setup-production.XXXXXX")"
    trap 'rm -f "${env_file}"' EXIT

    local host="${target#*@}"
    grep -v '^RICHI_MQTT_HOST=' "${PROJECT_DIR}/.env" \
        | sed -e "s|^RICHI_APP_URL=.*|RICHI_APP_URL=\"https://${host}\"|" \
              -e "s|^RICHI_API_URL=.*|RICHI_API_URL=\"https://${host}/api\"|" \
        > "${env_file}"
    local editor
    editor="$(find_editor)"
    # Unquoted to support editors with arguments, e.g. EDITOR="code --wait"
    # shellcheck disable=SC2086
    ${editor} "${env_file}"

    ssh "${target}" "\
        mkdir -p ${deploy_dir} && \
        umask 077 && cat > ${deploy_dir}/.env" < "${env_file}"
    echo "Uploaded .env to ${target}:~/${deploy_dir}"

    echo "Deploy by pushing to GitHub, see .github/workflows"
}

main "$@"
