# Modularization roadmap

Goal: keep every production module small and domain-focused, with boot entry
generation separated by bootloader typology so new boot systems can be added
without touching the generation engine.

Development remains local: no git operations, caches under `.cargo`, temporary
files under `.tmp`.

## Target layout

```
crates/xgen-core/src/
  engine.rs            Engine handle
  reporter.rs          Reporter trait
  config/
    mod.rs             Config and path derivation
    choices.rs         backend/boot/package choices
  util/
    mod.rs             re-exports
    command.rs         process execution and privilege
    fs.rs              atomic writes, hashes, copies
    path.rs            safe relative paths
    time.rs            timestamps
    version.rs         version ordering
  state/
    mod.rs             readable-state guard
    ids.rs             generation id enumeration/allocation
    pointers.rs        current and pending
    manifests.rs       manifest/pinned/snapshot access
    running.rs         running id, cmdline, subvolume helpers
  manifest/
    mod.rs             system manifest schema 2 + home manifest re-export
    system.rs
    home.rs
  capture/
    mod.rs
    packages.rs
    services.rs
    migrations.rs
    host.rs            hostname, kernel release, tooling version
  backend/
    mod.rs             resolution
    dir.rs
    btrfs/
      mod.rs
      show.rs
      snapshot.rs
      stream.rs
      mount.rs
      quota.rs
  snapshot/
    mod.rs
    create.rs
    fstab.rs
    mount.rs
  kernel/
    mod.rs
    capture.rs
    table.rs
    store.rs
  boot/
    mod.rs             orchestration and shared cleanup
    model.rs           BootEntry/BootPlan
    plan.rs            keep/default/kernel planning
    writer.rs          BootWriter trait + registry
    systemd_boot.rs    loader entries, loader.conf, x.conf, rescue
    grub.rs            custom.cfg
    maintenance.rs     legacy dirs, unused kernels, free space
  lifecycle/
    mod.rs
    new.rs
    rollback.rs
    manifest.rs
    dedupe.rs
  inspect/
    mod.rs
    list.rs
    status.rs
    diff.rs
    verify.rs
    captures.rs
  retention/
    mod.rs
    pin.rs
    delete.rs
    prune.rs
  restore/
    mod.rs             path restore
    files.rs           backup/copy helpers
    package.rs
  bundle/
    mod.rs
    types.rs
    export.rs
    import.rs
    gpg.rs
    archive/
      mod.rs
      format.rs
      create.rs
      extract.rs
      checksums.rs
  quota/
    mod.rs
    init.rs
    status.rs
    units.rs
  system/
    mod.rs
    model.rs
    current.rs
    plan.rs
    apply.rs
    pkg.rs
  home/
    mod.rs
    config.rs
    manifest.rs
    engine.rs
    capture.rs
    inspect.rs
    restore.rs
    prune.rs
  hash.rs              deterministic tree hash
  id.rs                GenerationId
  lock.rs              advisory lock
  error.rs
```

CLI target:

```
crates/xgen/src/
  main.rs
  output.rs
  cli/
    mod.rs
    global.rs
    system.rs
    home.rs
  run/
    mod.rs
    config.rs
    system.rs
    home.rs
    bundle.rs
    restore.rs
```

Tests stay split by domain; the shared fixture becomes a small module directory.

## Phases

1. **Roadmap and stable API**: `Engine`, `Reporter` and re-exports stay stable
   while internals move.
2. **Foundations**: engine/reporter/config/util.
3. **State and capture**: state, manifest, capture.
4. **OS adapters**: backend, snapshot, kernel.
5. **Boot typology**: introduce `BootWriter`, move systemd-boot and GRUB into
   separate writers, keep boot orchestration loader-agnostic.
6. **Generation operations**: lifecycle, inspect, retention, restore.
7. **Portability and user layers**: bundle, quota, system, home.
8. **CLI**: split clap definitions and dispatch by domain.
9. **Acceptance**: full fmt/clippy/test gate, dir backend suite, GPG suite,
   root-gated btrfs suite, and a compatibility audit against the Bash engine.

## Boot extensibility contract

- `boot::writer::BootWriter` has `name`, `present(boot_dir)` and
  `write(boot_dir, plan)`.
- `boot::writer::writers()` returns the active list.
- `systemd_boot.rs` owns loader entries, `loader.conf`, `x.conf` and
  `x-rescue.conf`.
- `grub.rs` owns `grub/custom.cfg`.
- `boot::plan` has no knowledge of either syntax: it only produces entries,
  default selection and kernel-copy bookkeeping.
- Adding another bootloader means adding one module and registering it; the
  lifecycle and kernel layers do not change.

## Result

All phases are complete. Every production domain is a directory module; the
largest production files are the flag declarations, the boot planner and the
bundle import/export orchestration (~200-225 lines). Boot entry writing is
split into `systemd_boot` and `grub` writers behind `BootWriter`.

## Test layout

Implementation files contain no test bodies. Unit tests live in `tests/`
subdirectories next to their module and are included with
`#[cfg(test)] #[path = "tests/<name>.rs"] mod tests;`. CLI integration tests
live in `crates/xgen/tests/` by typology. `./scripts/test.sh` runs the suite and
`./scripts/check.sh` runs fmt, clippy and tests.

## Acceptance

- Every file is domain-focused with a clear module entry point.
- `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and all tests
  pass.
- No behavior regression in the dir backend, bundle/GPG suites or boot tests.
- The compatibility audit lists every generation-management feature and its
  Rust location, plus the remaining integration work (packaging, hooks, ISO).
