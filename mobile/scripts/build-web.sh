#!/usr/bin/env bash
# Builds the interface in the web repository (Ilya-spein/langflow) for Android and puts it into www/.
#
#   npm run web -- <path to langflow>
#
# Same build as the desktop app (.github/actions/web), other shell. The web repository needs `npm ci`
# first. The version is the one in mobile/package.json.
set -euo pipefail

fail() { echo "[web] $1" >&2; exit 1; }

mobile=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
[ $# -eq 1 ] || fail "usage: build-web.sh <path to langflow>"
web=$(cd "$1" && pwd) || fail "no folder $1"
[ -f "$web/scripts/build-app.mjs" ] || fail "$web is not the web repository"

version=$(node -p 'require(process.argv[1]).version' "$mobile/package.json")
export REACT_APP_SHELL=capacitor REACT_APP_API_ORIGIN=https://www.fluenvo.com REACT_APP_APP_VERSION="$version"
(cd "$web" && npm run build:app)

# An older web repository ignores REACT_APP_SHELL and builds the desktop interface.
built=$(node -p 'const b = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")); `${b.shell} ${b.version}`' "$web/build-app/app-build.json")
[ "$built" = "capacitor $version" ] || fail "expected the interface for capacitor $version, got $built"

rm -rf "$mobile/www"
cp -R "$web/build-app" "$mobile/www"
echo "[web] interface $version is in www/"
