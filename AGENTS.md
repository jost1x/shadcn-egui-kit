# Repository rules

## Git

- Use Conventional Commits with the format `type(scope): subject`. The scope is optional.
- Write every commit message in English, including its subject and any body or footer. Use an imperative verb in the subject.
- Keep each commit focused on one responsibility. Separate independent features, fixes, refactors, documentation, and tooling changes.
- Keep generated Cargo artifacts and snapshot comparison files out of Git. Commit `Cargo.lock` and the reference snapshots.

## Local checks

- Run `pre-commit install` after cloning to enable the `pre-commit` and `commit-msg` hooks.
- Keep hooks enabled. Fix failures before committing.
