# Scaffold Artifact Validation

The generated archive should satisfy these checks:

- [ ] Root contains `AGENTS.md`, `CLAUDE.md`, and `AI_CONTEXT.md`.
- [ ] `PROJECT_STATE.md` names exactly one active lesson.
- [ ] Every slice on the roadmap has a corresponding lesson file.
- [ ] The Rust workspace contains only path/local dependencies.
- [ ] Shell scripts pass `bash -n`.
- [ ] TOML files parse.
- [ ] `./scripts/verify.sh` passes where Rust is installed.
- [ ] Generated `target`, ROM, and disk files are ignored.
