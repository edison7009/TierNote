# Bilingual starter library

TierNote keeps one logical knowledge library rather than two independent copies.

## File pairing

- The canonical Chinese starter article remains `name.md`.
- Its maintained English companion is `name.en.md`.
- Both files keep the same logical `id`.
- English companions include:

```yaml
locale: en
translation_of: path/to/name.md
```

The application selects `name.en.md` when the interface language is English. If the companion is
missing, it falls back to `name.md` instead of hiding the article.

## User-authored notes

User-created Markdown is not duplicated automatically. A note without a companion remains
available in its original language under either interface language. This avoids machine
translation silently changing personal records.

## Translation rules

- Preserve URLs, citations, identifiers, tables, numbers, units, evidence grades, and safety
  boundaries.
- Do not strengthen causal language or add claims absent from the source.
- Keep product names, study names, and scientific terminology traceable to the original.
- English citations and legal terminology may retain an official Chinese name inside otherwise
  English prose. A complete Han-only line is still treated as untranslated content.
- Update both members of a maintained pair when starter content changes.

## Evidence life guide

The 33 numbered files in `starter-knowledge/dossiers/` are one maintained set. Keep their
`how-to-live-better-NN` IDs and Chinese canonical filenames stable when refreshing the content.
The upstream repositories and pinned revisions are recorded in `CODEX_HANDOFF.md`; repository
navigation and attribution banners are intentionally not part of the reader-facing notes.

## Retrieval

AI retrieval prefers the companion matching the current interface language. User-authored notes
and selected page context remain eligible regardless of language.
