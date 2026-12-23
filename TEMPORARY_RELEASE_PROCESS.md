# Temporary Windows release distribution

This repository temporarily distributes the Windows v1.0.0 binaries through the
`temporary-release-files` branch because GitHub Release/tag publishing permissions
are not currently available to the maintainer's connected automation.

## Current package

- Version: 1.0.0
- Tested source commit: f5f94a470811c2978e5e2d94c6b6e12ff4fe2f91
- Platform: Windows x64
- Files in the `temporary-release-files` branch:
  - `release/ACE-Setup-1.0.0.exe`
  - `release/ACE-Portable-1.0.0-win-x64.zip`
  - `release/SHA256SUMS.txt`

The files are copied from the successful `Windows desktop package` workflow run,
not rebuilt locally. The workflow verifies the package before publishing the
temporary branch snapshot.

## Download while this arrangement is active

Open the [temporary release files branch](https://github.com/angelicka444-gif/adaptive-copy-engine/tree/temporary-release-files/release)
and download the required file. The raw-file URLs are:

- [ACE installer](https://raw.githubusercontent.com/angelicka444-gif/adaptive-copy-engine/temporary-release-files/release/ACE-Setup-1.0.0.exe)
- [Portable ZIP](https://raw.githubusercontent.com/angelicka444-gif/adaptive-copy-engine/temporary-release-files/release/ACE-Portable-1.0.0-win-x64.zip)
- [SHA-256 checksums](https://raw.githubusercontent.com/angelicka444-gif/adaptive-copy-engine/temporary-release-files/release/SHA256SUMS.txt)

## Migration to a normal GitHub Release

This is a temporary workaround, not the intended permanent release process.
Once the repository connection has tag/release permissions:

1. Create tag `v1.0.0` at the tested source commit listed above.
2. Run the existing Windows desktop package workflow for that tag.
3. Confirm the GitHub Release contains the installer, portable ZIP, and checksum file.
4. Verify the release asset checksums against `SHA256SUMS.txt`.
5. Remove the temporary artifact-commit step from
   `.github/workflows/desktop-package.yml` and delete the
   `temporary-release-files` branch after the normal release is verified.

Do not treat the temporary branch as a GitHub Release or create a second
version tag until the normal release has been verified.
