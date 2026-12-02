#!/usr/bin/env bash
# ---------------------------------------------------------------------------
# sanitize.sh - output scrubbing library for shell scripts.
#
# Source this file, call sanitize_init once, then either:
#   * route a value through sanitize_string, or
#   * pipe a stream through sanitize_stream, or
#   * in bash, run `sanitize_apply` to filter everything the script prints:
#       exec > >(sanitize_stream) 2>&1
#
# It removes secret VALUES, not just secret-looking keys:
#   * any value registered with sanitize_add (and non-empty values of known
#     sensitive variables: SURREAL_*, MERZAH_*, TOKEN, PASSWORD, ...),
#   * any non-empty value read from the app .env / scripts/.auth_state,
#   * userinfo in URLs (scheme://user:pass@host -> scheme://***:***@host),
#   * JSON string values for secret-looking keys ("password", "token", ...,
#     "data" in auth responses, etc.),
# are replaced with ***. Nothing read from those files is ever printed by
# this library, and it never sources .env / .auth_state.
#
# Values shorter than 4 characters are not scrubbed (too collision-prone to
# replace safely), so don't put real secrets in 1-3 character values.
# ---------------------------------------------------------------------------

# shellcheck shell=bash

_sanitize_rules_file=""

# Escape a literal string for use as a POSIX basic regex.
_sanitize_escape_regex() {
    # Escape regex metacharacters (BRE + ERE) and the sed delimiter '|'.
    printf '%s' "$1" | sed -e 's/[][\.*^$\/|()+?{}]/\\&/g'
}

# Register one secret value to scrub. Ignores empty/short values.
sanitize_add() {
    local value="${1-}"
    [ -n "$value" ] || return 0
    [ "${#value}" -ge 4 ] || return 0
    [ -n "$_sanitize_rules_file" ] || return 0
    local escaped
    escaped=$(_sanitize_escape_regex "$value")
    printf 's|%s|***|g\n' "$escaped" >> "$_sanitize_rules_file"
}

# Register a variable's current value by name.
sanitize_add_var() {
    local name="${1-}"
    local value=""
    # bash indirect expansion; empty if unset
    value="${!name:-}"
    sanitize_add "$value"
}

# Read a single KEY=value from a dotenv-style file WITHOUT sourcing it.
# Registers the value for scrubbing; never prints it.
_sanitize_add_from_file() {
    local file="$1"
    local key="$2"
    local value
    [ -f "$file" ] || return 0
    value=$(grep -E "^[[:space:]]*${key}[[:space:]]*=" "$file" 2>/dev/null \
        | tail -n1 \
        | sed -E "s/^[^=]*=[[:space:]]*//" \
        | tr -d '\r' \
        | sed -E "s/[[:space:]]+#.*$//" \
        | sed -E "s/^\"(.*)\"$/\1/; s/^'(.*)'$/\1/" || true)
    sanitize_add "$value"
}

# Collect sensitive values. Call once, after sourcing.
sanitize_init() {
    local script_dir repo_root
    script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    repo_root="$(cd "$script_dir/.." && pwd)"

    _sanitize_rules_file="$(mktemp)"
    : > "$_sanitize_rules_file"

    # sensitive shell environment variables
    local name
    for name in \
        SURREAL_URL SURREAL_USER SURREAL_PASS SURREAL_PASSWORD SURREAL_NS SURREAL_DB \
        SURREAL_PORT SURREAL_TOKEN SURREAL_AUTH \
        MERZAH_BASE_URL MERZAH_TOKEN MERZAH_USER_LAT MERZAH_USER_LON \
        USER_LAT USER_LON USER_LAT_F USER_LON_F \
        TOKEN PASSWORD PERSONNEL_PASSWORD AUTH_TOKEN MERZAH_TOKEN \
        MOBILE EMAIL USERNAME MOSQUE_1_ID MOSQUE_2_ID MOSQUE_3_ID \
        SURREAL_USERNAME SURREAL_ACCESS_KEY SURREAL_SECRET_KEY; do
        sanitize_add_var "$name"
    done

    # any value in the app .env / scripts/.auth_state
    local env_file="$repo_root/.env"
    local state_file="$script_dir/.auth_state"
    local key
    # keys we know live in these files (never prints values)
    for key in \
        SURREAL_URL SURREAL_USER SURREAL_PASS SURREAL_PASSWORD SURREAL_NS SURREAL_DB \
        SURREAL_PORT SURREAL_USERNAME SURREAL_ACCESS_KEY SURREAL_SECRET_KEY SURREAL_TOKEN \
        USER_LAT USER_LON USER_LAT_F USER_LON_F \
        TOKEN MOBILE EMAIL USERNAME PASSWORD MERZAH_TOKEN; do
        _sanitize_add_from_file "$env_file" "$key"
        _sanitize_add_from_file "$state_file" "$key"
    done

    # always scrub URL userinfo, registered values, and secret JSON keys
    return 0
}

# Apply scrubbing to a single string.
sanitize_string() {
    printf '%s' "${1-}" | sanitize_stream
}

# Filter a stream on stdin. Nothing in the input is persisted; only output.
sanitize_stream() {
    local rules=/dev/null
    [ -n "$_sanitize_rules_file" ] && [ -s "$_sanitize_rules_file" ] && rules="$_sanitize_rules_file"
    sed -E -f "$rules" \
        -e 's#([A-Za-z][A-Za-z0-9+.-]*://)[^/@[:space:]]+:[^/@[:space:]]+@#\1***:***@#g' \
        -e 's#("(password|passwd|pass|secret|token|session_token|auth|authorization|key|api_key|access_token|refresh_token|data)"[[:space:]]*:[[:space:]]*")[^"]*(")#\1***\3#gI' \
        -e 's#((password|passwd|pass|secret|token|session_token|auth|authorization|key|api_key|access_token|refresh_token|SURREAL|MERZAH)[A-Za-z0-9_]*[[:space:]]*=[[:space:]]*)[^[:space:]\"]+#\1***#gI' \
        -e 's#(Authorization:[[:space:]]+(Basic|Bearer|bearer)[[:space:]]+)[^[:space:]]+#\1***#gI'
}

# Route all script output through the scrubber (bash process substitution).
sanitize_apply() {
    exec > >(sanitize_stream) 2>&1
}
