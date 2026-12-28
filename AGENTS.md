# AltEgo 2: notes for agents

## Versioning

Every change bumps the version, following semantic versioning:

- **Breaking change** (saved graphs or settings stop loading, a feature is
  removed): increment **major**, reset minor and patch to 0.
- **Minor change** (new feature, backwards compatible): increment **minor**,
  reset patch to 0.
- **Patch** (bug fix, internal cleanup): increment **patch**.

Set the same version in all three places, then refresh `Cargo.lock` with
`cargo check`:

1. `version` in `src-ui/Cargo.toml`
2. `version` in `src-tauri/Cargo.toml`
3. `version` in `src-tauri/tauri.conf.json`

One set of changes that ships together needs one bump, sized by its largest
change.
