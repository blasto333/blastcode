#!/usr/bin/env bash
# Run one trusted repository command against a temporary CPU model on an Ubuntu runner.
set -euo pipefail
umask 077

if (( $# == 0 )); then
    echo "Usage: bash .github/scripts/start-repair-model.sh command [args...]" >&2
    exit 2
fi

work=$(mktemp -d "${RUNNER_TEMP:?Expected a GitHub-hosted runner}/blasto-model.XXXXXXXX")
server_pid=
client_pid=

stop_child() {
    local pid=$1
    if [[ -n "$pid" ]] && kill -TERM "$pid" 2>/dev/null; then
        for _ in {1..30}; do
            kill -0 "$pid" 2>/dev/null || break
            sleep 0.1
        done
        kill -KILL "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    fi
}

cleanup() {
    trap '' HUP INT TERM
    stop_child "$client_pid"
    stop_child "$server_pid"
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

# Neither curl nor the inference server needs credentials or runner configuration.
clean=(env -i PATH=/usr/bin:/bin HOME="$work" TMPDIR="$work" LANG=C.UTF-8)
download() {
    local file=$1 url=$2 digest=$3
    "${clean[@]}" curl --disable --fail --silent --show-error --location \
        --proto '=https' --proto-redir '=https' --max-redirs 6 \
        --retry 3 --retry-all-errors --retry-max-time 300 --connect-timeout 15 --max-time 300 \
        --output "$work/$file" "$url"
    if ! printf '%s  %s\n' "$digest" "$work/$file" | sha256sum --check --strict --status -; then
        echo "SHA-256 verification failed for $file." >&2
        exit 1
    fi
}

# Digests come from the GitHub release asset and the Qwen repository's LFS pointer.
download llama.tar.gz \
    https://github.com/ggml-org/llama.cpp/releases/download/b13368/llama-b13368-bin-ubuntu-x64.tar.gz \
    20bc773e5520fd593df1cd7f51d9845f4b7e565296fbda940db739727358ba83
download model.gguf \
    https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/resolve/f86cb2c1fa58255f8052cc32aeede1b7482d4361/qwen2.5-coder-1.5b-instruct-q8_0.gguf \
    507de59046601282ba768a9789900e6ccf60ed93ddf346730b7c68eb0715bc47
"${clean[@]}" tar -xzf "$work/llama.tar.gz" -C "$work" --no-same-owner --no-same-permissions

if (exec 3<>/dev/tcp/127.0.0.1/18089) 2>/dev/null; then
    echo "Local model port 18089 is already in use." >&2
    exit 1
fi
(
    cd "$work"
    exec "${clean[@]}" ./llama-b13368/llama-server -m model.gguf --alias blasto \
        --host 127.0.0.1 --port 18089 --offline --no-webui --jinja \
        --gpu-layers 0 --parallel 1 --ctx-size 4096 --temp 0 --seed 1
) </dev/null >/dev/null 2>&1 &
server_pid=$!

wait_for_model() {
    local deadline=$((SECONDS + 120))
    while (( SECONDS < deadline )) && kill -0 "$server_pid" 2>/dev/null; do
        if [[ $("${clean[@]}" curl --disable --silent --max-time 2 --output /dev/null \
            --write-out '%{http_code}' http://127.0.0.1:18089/health) == 200 ]]; then
            return 0
        fi
        sleep 1
    done
    echo "The local repair model exited or did not become ready within 120 seconds." >&2
    return 1
}
wait_for_model

# Preserve toolchain access for the verifier, keeping the model's environment separate.
client=(env -i PATH="$PATH" HOME="$HOME" RUNNER_TEMP="$RUNNER_TEMP" RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.88.0}")
if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
    client+=("GITHUB_STEP_SUMMARY=$GITHUB_STEP_SUMMARY")
fi
if [[ "${OPEN_PR:-false}" == true ]]; then
    client+=("OPEN_PR=true" "GITHUB_OUTPUT=${GITHUB_OUTPUT:?Expected a GitHub step output file}")
fi
"${client[@]}" "$@" &
client_pid=$!
status=0
wait "$client_pid" || status=$?
client_pid=
exit "$status"
