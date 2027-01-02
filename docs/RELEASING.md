# Releasing

Releases are automatic. When `main` receives a commit whose version in `Cargo.toml` has no release yet,
`.github/workflows/release.yml` builds every package, writes and signs `update.json`, creates the tag
`vX.Y.Z` and publishes the GitHub Release. Nobody creates tags or releases by hand. Installed copies of the GitHub edition then
offer the new version. The Microsoft Store edition has no update code; the Store updates it.

## The signing key (once)

The app installs an update only if `update.json` is signed with the project's
[minisign](https://jedisct1.github.io/minisign/) key. Create the key on your own computer, never in CI.

1. Install minisign: `sudo zypper install minisign`, `sudo apt install minisign`,
   `sudo dnf install minisign`, `brew install minisign` or `winget install jedisct1.minisign`.
2. Create the key in a folder outside the repository:

   ```sh
   umask 077
   mkdir -p ~/minisign-control-panel && cd ~/minisign-control-panel
   minisign -G -W -p minisign.pub -s minisign.key
   ```

   `-W` makes a key without a password, because the workflow has nobody to type it. Whoever has
   `minisign.key` can sign updates: treat it like a password.
3. **Public key** – the second line of `minisign.pub`, starting with `RW`. It is not secret. Put it in
   `PUBLIC_KEY` in `crates/platform/src/update/mod.rs` and commit it.
4. **Secret key** – the whole content of `minisign.key` (both lines) goes into the repository secret
   `MINISIGN_KEY`: GitHub › Settings › Secrets and variables › Actions › New repository secret. Or:

   ```sh
   gh secret set MINISIGN_KEY --repo onurdrsn/control-panel < minisign.key
   ```

### Backup

Keep two offline copies of `minisign.key`, for example in a password manager and on an encrypted USB
stick, then delete the working copy. GitHub never shows a secret again, so it is not a backup.

* **Key lost**: installed copies cannot verify releases signed with a new key. Create a new key,
  change `PUBLIC_KEY`, and tell users to install that one version by hand from the release page.
* **Key leaked**: replace the secret and `PUBLIC_KEY` at once, publish a new version, and announce
  that it has to be installed by hand. Older copies still trust the old key.

## The publisher (once)

Every package gets its publisher from repository variables (Settings › Secrets and variables › Actions ›
Variables), never from a name in the code. The values are in Partner Center › Product identity:

| Variable | Used in |
| --- | --- |
| `MSIX_PUBLISHER_NAME` | `.exe` properties (also in the portable zip), setup, `.deb`, `.rpm`, `.dmg`, MSIX display name |
| `MSIX_NAME`, `MSIX_PUBLISHER` | identity of the MSIX |

The build fails when one is missing. There is one `.msix`, the Store edition: upload the file of the
GitHub Release to Partner Center. Windows installs it only after the Store has signed it.

## Every release

1. Raise the version, either way:
   * in a pull request: change it in `Cargo.toml` and `CMakeLists.txt`, run `cargo update --workspace`,
     and rename `## [Unreleased]` in `CHANGELOG.md` to `## [X.Y.Z] - YYYY-MM-DD` (it becomes the release notes);
   * on `main`: `scripts/release.sh` (or `minor`, `major`, or a version) does all of that and pushes.
2. Merge it. A merge that does not change the version publishes nothing.
3. Watch the workflow. The publish job fails without `MINISIGN_KEY`, and when the signature does not
   match `PUBLIC_KEY`. Nothing is published then; fix it and re-run the failed job.
4. Check that the release contains `update.json` and `update.json.minisig`.

Versions are always `X.Y.Z`. Running the workflow by hand only builds the packages, without a release.

## What the app checks

| Step | Refused when |
| --- | --- |
| Tag from the GitHub API | not exactly `vX.Y.Z`, or not newer than the running version |
| `update.json` + `update.json.minisig` | signature missing or invalid, or the version differs from the tag |
| Package from `releases/download/<tag>/` | size or SHA-256 differs from `update.json` |
| Consent | the user does not agree |
| .deb / .rpm | the root helper repeats signature, version, size and hash on its own copy |

A refused download is deleted and nothing runs. Portable, MSIX, `make install` and macOS copies open
the release page instead.
