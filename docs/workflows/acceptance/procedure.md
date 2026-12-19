# Candidate verification

1. Inspect the revision, complete reachable history and diff. Check identities, URLs, credentials, CI metadata, generated artifacts and every tracked path. Keep operator files outside the public tree.
2. On matching isolated machines run make build, make ci and make bench for each implementation. Exercise minimal and web, then PROFILE=release. Check the release on its own OS and architecture. Inspect scanner output, skipped checks and component counts.
3. On the browser runner use the README commands to compare parsed trees, execute the portable assertions and test both loopback servers. Record the actual browser and OS versions.
4. Compare with the last accepted baseline on matching machines. Investigate every warning and failed check. Record the exact revision and artifact hashes outside the artifacts. Reject incomplete Tier 1 coverage.
5. The distribution operator independently checks branch and tag protection, protected CI success and the approved object IDs. Use a clean full clone, a separate reviewed publisher with a scoped identity and pinned host keys, and a single serialized job. Permit only fast-forward main plus individually selected stable tags. Verify the destination after every push. Stop and alert on conflicts. Never mirror issues, other branches, package registries or release assets.
