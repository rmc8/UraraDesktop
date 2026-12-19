#!/usr/bin/env bash
# Set up and use a local self-signed code-signing certificate for macOS builds.
# A stable signing identity keeps the Keychain ACL trusted across rebuilds,
# so macOS stops asking for permission after every binary change.
#
# Usage:
#   scripts/macos-dev-signing.sh setup
#   scripts/macos-dev-signing.sh trust
#   scripts/macos-dev-signing.sh trust-admin
#   scripts/macos-dev-signing.sh trust-ssh
#   scripts/macos-dev-signing.sh sign [app-path]
#
# State is stored outside the repository under
# ~/Library/Application Support/UraraDesktop/dev-signing.
set -euo pipefail

IDENTITY="Urara Desktop Dev"
BUNDLE_ID="com.rmc8.desktop.urara"
STATE_DIR="$HOME/Library/Application Support/UraraDesktop/dev-signing"
KEYCHAIN="$STATE_DIR/urara-dev.keychain-db"
PASSWORD_FILE="$STATE_DIR/keychain-password"
CERT="$STATE_DIR/cert.pem"
DEFAULT_APP="src-tauri/target/debug/bundle/macos/Urara Desktop.app"

require_macos() {
  if [ "$(uname -s)" != "Darwin" ]; then
    echo "This script only runs on macOS." >&2
    exit 1
  fi
}

read_password() {
  if [ ! -f "$PASSWORD_FILE" ]; then
    echo "Signing keychain is not initialized. Run: $0 setup" >&2
    exit 1
  fi
  cat "$PASSWORD_FILE"
}

is_trusted() {
  [ -f "$KEYCHAIN" ] || return 1
  security find-identity -v -p codesigning "$KEYCHAIN" 2>/dev/null |
    grep -Fq "$IDENTITY"
}

setup() {
  require_macos
  mkdir -p "$STATE_DIR"
  chmod 700 "$STATE_DIR"

  if [ -f "$KEYCHAIN" ] && [ -f "$CERT" ] && [ -f "$PASSWORD_FILE" ]; then
    echo "Signing identity already exists: $IDENTITY"
  else
    umask 077
    local password tmp
    tmp="$(mktemp -d)"
    # shellcheck disable=SC2064
    trap "rm -rf '$tmp'" EXIT
    password="$(openssl rand -hex 24)"
    printf '%s' "$password" > "$PASSWORD_FILE"
    chmod 600 "$PASSWORD_FILE"

    openssl req -x509 -newkey rsa:2048 \
      -keyout "$tmp/key.pem" -out "$CERT" -days 3650 -nodes \
      -subj "/CN=$IDENTITY" \
      -addext "keyUsage=critical,digitalSignature" \
      -addext "extendedKeyUsage=critical,codeSigning" \
      -addext "basicConstraints=critical,CA:FALSE" >/dev/null 2>&1
    openssl pkcs12 -export -legacy \
      -out "$tmp/cert.p12" -inkey "$tmp/key.pem" -in "$CERT" \
      -passout "pass:$password" >/dev/null 2>&1

    security create-keychain -p "$password" "$KEYCHAIN"
    security unlock-keychain -p "$password" "$KEYCHAIN"
    security import "$tmp/cert.p12" -k "$KEYCHAIN" -P "$password" \
      -T /usr/bin/codesign -T /usr/bin/security >/dev/null
    security set-key-partition-list \
      -S apple-tool:,apple:,codesign: -s -k "$password" "$KEYCHAIN" >/dev/null
    echo "Created signing identity: $IDENTITY"
  fi

  if is_trusted; then
    echo "Certificate is trusted for code signing."
  else
    cat <<EOF
The certificate is not trusted yet. Run this once from your terminal
(it may ask for your login password or Touch ID):

  scripts/macos-dev-signing.sh trust

Then launch the app once and choose "Always Allow" when macOS asks for
Keychain access. Future rebuilds signed with this identity will not prompt.
EOF
  fi
}

trust() {
  require_macos
  setup
  if is_trusted; then
    echo "Certificate is already trusted for code signing."
    return
  fi
  if security add-trusted-cert -r trustRoot -p codeSign -k "$KEYCHAIN" "$CERT"; then
    if is_trusted; then
      echo "Certificate is now trusted for code signing."
      return
    fi
  fi
  cat >&2 <<EOF
Could not add the certificate to the user trust settings from this terminal.
This usually means the shell has no GUI authorization session (IDE terminal,
SSH, CI, etc.). Try one of these instead:

1. Run this script from the macOS Terminal.app (not an IDE terminal or SSH):
     scripts/macos-dev-signing.sh trust
   Or run the admin-trust command once (asks for your login password):
     scripts/macos-dev-signing.sh trust-admin
   Over SSH, use (asks for your login password and restores the rule after):
     scripts/macos-dev-signing.sh trust-ssh

2. Open "$CERT" in Keychain Access, expand Trust, and set Code Signing to
   "Always Trust" for the "Urara Desktop Dev" certificate.

3. If trust cannot be applied on this machine, fall back to ad-hoc signing and
   accept a Keychain permission prompt after each rebuild.
EOF
  exit 1
}

trust_ssh() {
  require_macos
  setup
  if is_trusted; then
    echo "Certificate is already trusted for code signing."
    return
  fi
  if [ "$(id -u)" -eq 0 ]; then
    echo "Run trust-ssh as your normal user (not root); it invokes sudo only for the authorization change." >&2
    exit 1
  fi
  local backup
  backup="$(mktemp)"
  security authorizationdb read com.apple.trust-settings.user > "$backup"
  restore_authdb() {
    sudo security authorizationdb write com.apple.trust-settings.user < "$backup" >/dev/null 2>&1 || true
    rm -f "$backup"
  }
  trap restore_authdb EXIT
  sudo security authorizationdb write com.apple.trust-settings.user allow
  security add-trusted-cert -r trustRoot -p codeSign -k "$KEYCHAIN" "$CERT"
  restore_authdb
  trap - EXIT
  if is_trusted; then
    echo "Certificate is now trusted for code signing."
  else
    echo "Trust was not applied." >&2
    exit 1
  fi
}

trust_admin() {
  require_macos
  setup
  if is_trusted; then
    echo "Certificate is already trusted for code signing."
    return
  fi
  sudo security add-trusted-cert -d -r trustRoot -p codeSign \
    -k /Library/Keychains/System.keychain "$CERT"
  if is_trusted; then
    echo "Certificate is now trusted for code signing."
  else
    echo "Trust was not applied. Check the sudo output or set Code Signing to Always Trust in Keychain Access." >&2
    exit 1
  fi
}

sign_app() {
  require_macos
  setup
  local app="${1:-$DEFAULT_APP}"
  if [ ! -d "$app" ]; then
    echo "App bundle not found: $app" >&2
    exit 1
  fi
  local password
  password="$(read_password)"
  security unlock-keychain -p "$password" "$KEYCHAIN"
  codesign --force --keychain "$KEYCHAIN" --sign "$IDENTITY" \
    --identifier "$BUNDLE_ID" --timestamp=none "$app"
  codesign --verify --strict --verbose=2 "$app"
  echo "Signed: $app"
  codesign -d -r- "$app" 2>&1 | tail -n 1
  if ! is_trusted; then
    echo "Note: certificate is not trusted yet. Run: $0 trust" >&2
  fi
}

command="${1:-setup}"
case "$command" in
  setup) setup ;;
  trust) trust ;;
  trust-admin) trust_admin ;;
  trust-ssh) trust_ssh ;;
  sign)
    shift
    sign_app "${1:-$DEFAULT_APP}"
    ;;
  *)
    echo "Usage: $0 [setup|trust|trust-admin|trust-ssh|sign [app-path]]" >&2
    exit 2
    ;;
esac
