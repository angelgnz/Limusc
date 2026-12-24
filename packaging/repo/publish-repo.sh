#!/usr/bin/env bash
set -euo pipefail

DIST_DIR="${1:?usage: publish-repo.sh DIST_DIR REPO_DIR GPG_KEY_ID}"
REPO_DIR="${2:?usage: publish-repo.sh DIST_DIR REPO_DIR GPG_KEY_ID}"
GPG_KEY_ID="${3:?usage: publish-repo.sh DIST_DIR REPO_DIR GPG_KEY_ID}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [ -n "${GNUPGHOME:-}" ]; then
  mkdir -p "${GNUPGHOME}"
  if ! grep -qxF 'pinentry-mode loopback' "${GNUPGHOME}/gpg.conf" 2>/dev/null; then
    printf 'batch\npinentry-mode loopback\n' >> "${GNUPGHOME}/gpg.conf"
  fi
fi

mkdir -p \
  "${REPO_DIR}" \
  "${REPO_DIR}/apt/pool/main/l/limusc" \
  "${REPO_DIR}/apt/dists/stable/main/binary-amd64" \
  "${REPO_DIR}/rpm/Packages" \
  "${REPO_DIR}/arch/x86_64"

touch "${REPO_DIR}/.nojekyll"
gpg --armor --export "${GPG_KEY_ID}" > "${REPO_DIR}/gpg.key"
gpg --batch --yes --dearmor -o "${REPO_DIR}/gpg.gpg" "${REPO_DIR}/gpg.key"

# 1. APT repository (replace only limusc .deb files, preserve all other packages)
shopt -s nullglob
debs=("${DIST_DIR}"/[Ll]imusc_*_amd64.deb)
if [ "${#debs[@]}" -eq 0 ]; then
  echo "error: no Limusc .deb packages found in ${DIST_DIR}" >&2
  exit 1
fi
rm -f "${REPO_DIR}/apt/pool/main/l/limusc/"[Ll]imusc_*.deb
for src_deb in "${debs[@]}"; do
  base_deb="$(basename "${src_deb}")"
  lower_deb="limusc_${base_deb#*_}"
  cp -f "${src_deb}" "${REPO_DIR}/apt/pool/main/l/limusc/${lower_deb}"
done

(
  cd "${REPO_DIR}/apt"
  dpkg-scanpackages -m pool/ > dists/stable/main/binary-amd64/Packages
  gzip -kf dists/stable/main/binary-amd64/Packages

  APT_CONF="$(mktemp)"
  trap 'rm -f "$APT_CONF"' EXIT
  cat > "$APT_CONF" <<'EOF'
APT::FTPArchive::Release {
  Origin "angelgnz";
  Label "angelgnz // pkg";
  Suite "stable";
  Codename "stable";
  Architectures "amd64";
  Components "main";
  Description "Central signed APT repository for angelgnz Linux packages";
};
EOF
  apt-ftparchive -c "$APT_CONF" release dists/stable > dists/stable/Release
)

gpg --batch --yes --pinentry-mode loopback --local-user "${GPG_KEY_ID}" \
  --armor --detach-sign -o "${REPO_DIR}/apt/dists/stable/Release.gpg" \
  "${REPO_DIR}/apt/dists/stable/Release"
gpg --batch --yes --pinentry-mode loopback --local-user "${GPG_KEY_ID}" \
  --clearsign -o "${REPO_DIR}/apt/dists/stable/InRelease" \
  "${REPO_DIR}/apt/dists/stable/Release"

# 2. RPM repository (replace only limusc .rpm files, preserve all other packages)
rpms=("${DIST_DIR}"/[Ll]imusc-*.x86_64.rpm)
if [ "${#rpms[@]}" -eq 0 ]; then
  echo "error: no Limusc .rpm packages found in ${DIST_DIR}" >&2
  exit 1
fi
rm -f "${REPO_DIR}/rpm/Packages/"[Ll]imusc-*.rpm
copied_rpms=()
for src_rpm in "${rpms[@]}"; do
  base_rpm="$(basename "${src_rpm}")"
  lower_rpm="limusc-${base_rpm#*-}"
  dest_rpm="${REPO_DIR}/rpm/Packages/${lower_rpm}"
  cp -f "${src_rpm}" "${dest_rpm}"
  copied_rpms+=("${dest_rpm}")
done
for dest_rpm in "${copied_rpms[@]}"; do
  rpmsign \
    --define "_gpg_name ${GPG_KEY_ID}" \
    --define "__gpg $(command -v gpg)" \
    --addsign "${dest_rpm}"
done

createrepo_c --update "${REPO_DIR}/rpm"
gpg --batch --yes --pinentry-mode loopback --local-user "${GPG_KEY_ID}" \
  --armor --detach-sign -o "${REPO_DIR}/rpm/repodata/repomd.xml.asc" \
  "${REPO_DIR}/rpm/repodata/repomd.xml"
install -m644 "${REPO_DIR}/gpg.key" "${REPO_DIR}/rpm/repodata/repomd.xml.key"

cat > "${REPO_DIR}/rpm/angelgnz-packages.repo" <<'EOF'
[angelgnz-packages]
name=angelgnz // pkg
baseurl=https://angelgnz.github.io/packages/rpm
enabled=1
gpgcheck=1
repo_gpgcheck=1
gpgkey=https://angelgnz.github.io/packages/gpg.key
EOF

# 3. Arch Linux Pacman repository (replace only limusc .pkg.tar.zst, preserve all other packages)
arch_pkgs=()
for pkg in "${DIST_DIR}"/[Ll]imusc-*-x86_64.pkg.tar.zst; do
  if [[ "$(basename "${pkg}")" != *-debug-* ]]; then
    arch_pkgs+=("${pkg}")
  fi
done
if [ "${#arch_pkgs[@]}" -eq 0 ]; then
  echo "error: no non-debug Limusc Arch .pkg.tar.zst packages found in ${DIST_DIR}" >&2
  exit 1
fi
rm -f "${REPO_DIR}/arch/x86_64/"[Ll]imusc-*.pkg.tar.zst*
cp -f "${arch_pkgs[@]}" "${REPO_DIR}/arch/x86_64/"
python3 "${SCRIPT_DIR}/build_pacman_db.py" "${REPO_DIR}/arch/x86_64" "angelgnz" "${GPG_KEY_ID}"

echo "Published Limusc APT, RPM, and Arch repository metadata in ${REPO_DIR}"
