# Bloodshot Rules (DSH Plugin)

When the `bloodshot` plugin is enabled:

1. **Read the skill first.** The official `bloodshot` skill (`skills/bloodshot/SKILL.md`) and its references describe the Blood language API, camera, lighting, materials, simulation, sound, rendering and QA. Load the matching reference before writing a film.
2. **Offline first.** `bloodshot_reference` reads the bundled references, examples, docs and scripts without needing any CLI. Use it to look up API names, recipes and limits.
3. **Check for the CLI.** Call `bloodshot_status` before running CLI tools. If no CLI is found, either point `BLOODSHOT_BIN` at a binary, set `BLOODSHOT_PROJECT` to a checkout, or keep authoring and reading references offline.
4. **Verify before rendering.** Run `bloodshot_verify` on a film and aim for `CLEAN`; then inspect stills with `bloodshot_still` before a full `bloodshot_render`. Finish with `bloodshot_qa`.
5. **Platform note.** Bloodshot ships standalone builds for macOS arm64 and Linux x86_64; on Android ARM64 the bundled references and skill work offline, and CLI tools need a host, a checkout built from source, or `BLOODSHOT_BIN`.
