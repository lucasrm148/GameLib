---
name: add-ui-feature
description: >-
  Use this skill when creating a new frontend feature slice in src/features/
  using CSS Modules with theme design tokens, React Context, i18n (pt-BR/en-US),
  and Vitest tests.
---

# Add Frontend UI Feature

Follow this runbook when building or extending a feature in `src/features/`.

## Steps

1. **Create the feature slice** under `src/features/<feature-name>/`:
   - `components/` — presentational and container React components.
   - `hooks/` — custom hooks consuming `src/ipc/` wrappers and React Context.
   - `context/` — feature-scoped React Context if shared UI state is needed.
   - `index.ts` — public barrel export for the feature.
2. **Style with CSS Modules + Design Tokens**:
   - Create `*.module.css` files referencing only CSS Custom Properties from `src/themes/` (e.g., `var(--color-surface)`, `var(--space-md)`, `var(--radius-sm)`).
   - Do not hardcode hex colors, raw pixel palettes, or external CSS-in-JS.
3. **Add i18n strings**:
   - Add all user-facing text keys to both `src/i18n/en-US.json` and `src/i18n/pt-BR.json`.
   - Ensure no raw Portuguese or English literals appear in JSX.
4. **Respect Protected Library state**:
   - Never cache or render protected game titles/covers in global UI state when the Protected Library is locked.
5. **Add Vitest unit tests** covering key rendering states, interactions, and IPC hook error/loading states.

## Verification

```bash
npx biome check src
npm run build
npm test
```
