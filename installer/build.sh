#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version=7.1.1
hash=8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0
url="https://github.com/jrsoftware/issrc/releases/download/is-${version//./_}/innosetup-$version-x64.exe"
setup="$root/.inno/setup/innosetup.exe"
compiler="$root/.inno/ISCC.exe"
export MSYS2_ARG_CONV_EXCL='*'
if [ ! -f "$compiler" ]; then
  mkdir -p "$root/.inno/setup"
  [ -f "$setup" ] || curl -sSfL -o "$setup" "$url"
  echo "$hash *$setup" | sha256sum -c -
  "$setup" /PORTABLE=1 /CURRENTUSER /VERYSILENT /SUPPRESSMSGBOXES /NORESTART "/DIR=$(cygpath -w "$root/.inno")"
  rm -r "$root/.inno/setup"
fi
program_version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -1)"
"$root/dev.sh" build --release --locked
"$compiler" /Qp "/DVersion=$program_version" "$(cygpath -w "$root/installer/swatter.iss")"
cp "$root/target/release/swatter.exe" "$root/target/installer/swatter-portable.exe"
