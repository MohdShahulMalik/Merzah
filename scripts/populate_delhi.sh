#!/bin/bash

# shellcheck source=/dev/null
. "$(dirname "${BASH_SOURCE[0]:-$0}")/sanitize.sh"
sanitize_init
sanitize_apply

# Configuration
BASE_URL="http://127.0.0.1:3000"
ENDPOINT="/mosques/add-mosque-of-region"
URL="${BASE_URL}${ENDPOINT}"

AUTH_STATE_FILE="$(dirname "$0")/.auth_state"

# Read a single key from a dotenv-style file without executing it as a shell
# script. The token is only parsed out of the file, the file is never sourced.
get_key() {
    local file="$1"
    local key="$2"
    local value
    value=$(grep -E "^[[:space:]]*${key}[[:space:]]*=" "$file" \
        | tail -n1 \
        | sed -E "s/^[^=]*=[[:space:]]*//" || true)
    # Strip trailing carriage return, surrounding single/double quotes and inline comments
    value=$(printf '%s' "$value" | tr -d '\r')
    value=$(printf '%s' "$value" | sed -E "s/[[:space:]]+#.*$//")
    value=$(printf '%s' "$value" | sed -E "s/^\"(.*)\"$/\1/; s/^'(.*)'$/\1/")
    printf '%s' "$value"
}

AUTH_TOKEN=$(get_key "$AUTH_STATE_FILE" TOKEN)

if [ -z "$AUTH_TOKEN" ]; then
    echo "ERROR: TOKEN must be set in $AUTH_STATE_FILE"
    exit 1
fi

# Regions to populate: "Name|South|West|North|East"
REGIONS=(
    "Jamia Hamdard, Delhi|28.51|77.24|28.53|77.26"
    "Mandawali, Delhi|28.61|77.28|28.64|77.31"
)

# Sessions expire after an hour, so a token saved by an earlier run can be
# dead even though the user still exists (and is still app_admin). Log in
# again with the credentials already in .auth_state and reload the token.
REFRESHED_TOKEN=0
refresh_auth_token() {
    if [ "$REFRESHED_TOKEN" -eq 1 ]; then
        return 1
    fi
    REFRESHED_TOKEN=1
    echo "  Session token expired; logging in again..."
    bash "$(dirname "$0")/login.sh" </dev/null >/dev/null 2>&1 || {
        echo "  Could not log in again. Run scripts/login.sh manually."
        return 1
    }
    AUTH_TOKEN=$(get_key "$AUTH_STATE_FILE" TOKEN)
    if [ -z "$AUTH_TOKEN" ]; then
        echo "  Login did not return a token. Run scripts/login.sh manually."
        return 1
    fi
    echo "  Logged in again."
    return 0
}

add_region() {
    local IFS='|'
    read -r name south west north east <<< "$1"
    
    local backoff=5
    local attempt=1
    
    echo "----------------------------------------------------"
    echo "Starting population for: $name"
    
    while true; do
        echo "[$(date +%T)] Attempt $attempt for $name..."
        
        # Send request using curl
        # Note: server_fn with Json codec expects a JSON object with arg names as keys
        response=$(curl -s -w "\n%{http_code}" -X POST "$URL" \
            -H "Content-Type: application/json" \
            -H "Authorization: Bearer ${AUTH_TOKEN}" \
            -d "{
                \"south\": $south,
                \"west\": $west,
                \"north\": $north,
                \"east\": $east
            }")

        http_code=$(echo "$response" | tail -n1)
        body=$(echo "$response" | sed '$d')

        if [ "$http_code" -eq 200 ]; then
            # Check if the ApiResponse contains an error
            # Robust check: Success if "error":null OR "error" is missing but "data" is present
            if echo "$body" | grep -q '"error":null' || ( ! echo "$body" | grep -q '"error":' && echo "$body" | grep -q '"data":' ); then
                echo "  SUCCESS"
                return 0
            else
                echo "  FAILED: server returned logic error"
            fi
        elif [ "$http_code" -eq 503 ] || [ "$http_code" -eq 500 ]; then
            echo "  FAILED: HTTP $http_code (OSM/Server Overload)"
        elif [ "$http_code" -eq 401 ] || [ "$http_code" -eq 403 ]; then
            echo "  FAILED: HTTP $http_code (auth)"
            if refresh_auth_token; then
                continue
            fi
            echo "  Check auth token. Not retrying."
            return 1
        else
            echo "  FAILED: HTTP $http_code"
        fi

        echo "  Retrying in $backoff seconds..."
        sleep "$backoff"
        
        attempt=$((attempt + 1))
        # Exponential backoff up to 2 minutes
        backoff=$((backoff * 2))
        if [ "$backoff" -gt 120 ]; then
            backoff=120
        fi
    done
}

echo "Starting Mosque Population Script"
echo "Target URL: $URL"

FAILURES=0
for region in "${REGIONS[@]}"; do
    add_region "$region" || FAILURES=$((FAILURES + 1))
done

echo "----------------------------------------------------"
if [ "$FAILURES" -eq 0 ]; then
    echo "All regions processed successfully!"
else
    echo "FAILED: $FAILURES region(s) did not populate"
    exit 1
fi
