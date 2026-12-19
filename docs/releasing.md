# Releasing Sinter Kit

Releases are cut from git tags. Pushing a tag `vX.Y.Z` runs
`.github/workflows/release.yml`, which:

1. builds the whole workspace in release mode and runs the test suite;
2. packages `sinter-kit-X.Y.Z.tar.gz` (source snapshot) and
   `sinter-kit-wasm-X.Y.Z.tar.gz` (the `sinter-kit-web` WASM build plus
   the React wrapper);
3. creates the GitHub Release for the tag, with notes taken from the
   matching section of `CHANGELOG.md` and the tarballs attached.

## Cut a release

1. Bump the version in the workspace `Cargo.toml` (and `site/package.json`
   if the site changed), move the `Unreleased` changelog entries under a
   new `## [X.Y.Z] — YYYY-MM-DD` heading.
2. Commit, then tag and push:

   ```sh
   git tag vX.Y.Z
   git push origin main vX.Y.Z
   ```

3. Watch the workflow in the repo's **Actions** tab; the Release appears
   under **Releases** when it finishes.

## Not automated (on purpose)

- **crates.io**: publishing the crates needs a registry token and a
  decision on crate names and versioning policy. It is a future step,
  done by hand until then — the workflow never publishes to crates.io.
- **The landing page**: Vercel deploys `site/` on every push to the
  production branch, independently of releases. See `site/README.md`.
