#!/usr/bin/env bash
# Signs Windows programs with Azure Trusted Signing through jsign, on Linux.
#
#     scripts/sign-windows.sh <file.exe>...
#
# Needs these environment variables (repository secrets in the Release
# workflow): AZURE_TENANT_ID, AZURE_CLIENT_ID, AZURE_CLIENT_SECRET (an app
# registration with the "Trusted Signing Certificate Profile Signer" role),
# TRUSTED_SIGNING_ENDPOINT (the region's host, such as
# eus.codesigning.azure.net), TRUSTED_SIGNING_ACCOUNT and
# TRUSTED_SIGNING_PROFILE. Without AZURE_CLIENT_ID it signs nothing and
# says so, so releases keep working before the certificate exists.
set -euo pipefail

for name in AZURE_TENANT_ID AZURE_CLIENT_ID AZURE_CLIENT_SECRET \
    TRUSTED_SIGNING_ENDPOINT TRUSTED_SIGNING_ACCOUNT TRUSTED_SIGNING_PROFILE; do
    if [[ -z "${!name:-}" ]]; then
        echo "Windows signing is not set up ($name is missing); leaving $* unsigned"
        exit 0
    fi
done

jar="${RUNNER_TEMP:-/tmp}/jsign-7.1.jar"
if [[ ! -f "$jar" ]]; then
    curl -fsSL -o "$jar" https://repo1.maven.org/maven2/net/jsign/jsign/7.1/jsign-7.1.jar
fi
token=$(curl -fsS -X POST \
    "https://login.microsoftonline.com/$AZURE_TENANT_ID/oauth2/v2.0/token" \
    --data-urlencode "client_id=$AZURE_CLIENT_ID" \
    --data-urlencode "client_secret=$AZURE_CLIENT_SECRET" \
    --data-urlencode "grant_type=client_credentials" \
    --data-urlencode "scope=https://codesigning.azure.net/.default" |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["access_token"])')
echo "::add-mask::$token"

for file in "$@"; do
    java -jar "$jar" \
        --storetype TRUSTEDSIGNING \
        --keystore "$TRUSTED_SIGNING_ENDPOINT" \
        --storepass "$token" \
        --alias "$TRUSTED_SIGNING_ACCOUNT/$TRUSTED_SIGNING_PROFILE" \
        --tsaurl http://timestamp.acs.microsoft.com \
        --tsmode RFC3161 \
        --name Spindle \
        --url https://github.com/Limpingg/spindle \
        "$file"
    echo "Signed $file"
done
