---
name: media-to-text
description: Read public articles and social posts or transcribe public audio, video, and local media files; turn the source into natural readable prose with a concise title and save it as an editable note. Use when the user asks to turn a link, article, post, recording, or video into a readable note.
---

# Media to text

Use TierNote's shared media runtime. Never install a downloader, speech engine, or model from this skill.

1. Extract one public URL or absolute local media path from the request.
2. For a local media path or a clearly playable media link such as YouTube, Bilibili, Douyin, TikTok, Xiaohongshu, Instagram Reels, Vimeo, Twitch, SoundCloud, or a direct audio/video file, call `transcribe_media` with the configured recognition mode.
3. For an X/Twitter status, call `web_fetch` first. Use substantial returned prose when `isArticle` is true or `hasPlayableMedia` is false. When `hasPlayableMedia` is true and `isArticle` is false, call `transcribe_media` and combine the post context with the transcript.
4. For Reddit, Weibo, Toutiao, Baijiahao, another webpage, or an unfamiliar public URL, call `web_fetch` first. If webpage reading fails or returns no substantial readable prose, call `transcribe_media` once because yt-dlp may support the source even when TierNote has no site-specific adapter.
5. Stop without writing a file if neither reading nor transcription returns usable source text. A login page, navigation text, error page, metadata alone, or an empty transcript is not usable source text.
6. Edit the article, post, or transcript into a faithful, comfortable reading experience using the rules below.
7. Derive the title from the edited note, not by copying the source's original headline.
8. Choose the note destination from the user's enabled Directory Structure Rules when they are present. Pass the selected literal folder name in `directory`; do not invent a category or save the note in `Downloads`, which is reserved for downloaded source media. If the user explicitly requested another destination, follow that request. If no directory rules are available, omit both `directory` and `path` so the note stays in the workspace root.
9. Call `save_note` once with the concise title, polished Markdown body, and chosen destination. For a public URL, also pass that URL in `sources`. Never reuse or overwrite an older note merely because it has the same source.
10. Return only the polished body text. Do not mention the runtime, model, API, source URL, file path, recognition errors, editing process, or completion status.

## Short-title contract

The `title` passed to `save_note` is the note heading and filename stem, so optimize it for TierNote's narrow left navigation.

- Match the requested language; otherwise use the transcript's dominant language.
- For Chinese, prefer 7–10 visible characters when the meaning can remain accurate. Count Latin letters and digits as visible characters. If a necessary proper name makes that range impossible, use the shortest faithful title rather than cutting the name or inventing an abbreviation.
- For English, prefer 3–6 words and keep the complete title within 40 characters when practical.
- Capture one central subject, result, question, or decision. Prefer a concrete noun phrase or a compact claim.
- Keep essential names, numbers, and time scope only when they distinguish the note. Remove channel names, series labels, decorative prefixes, repeated `AI` labels, and empty framing such as “关于…”, “一次分享”, “视频解读”, “完整解析”, or “值得关注”.
- Do not use clickbait, suspense, praise, conclusions, or certainty that the source does not support. Do not end with punctuation or put the title in quotation marks.
- Never place a duplicate H1 title in `content`; `save_note` adds it.

Shape examples only:

- `AI热榜：本周最值得关注的5个AI项目` → `本周五个AI项目`
- `The Five AI Projects Most Worth Watching This Week` → `Five AI Projects This Week`

## Faithful editorial polish

- Preserve the speaker's meaning, factual qualifiers, uncertainty, attribution, concrete names, numbers, and chronology. Never add a fact, opinion, emotion, example, quotation, transition, or conclusion that is absent from the source.
- Correct an apparent recognition error only when nearby context makes the correction clear. Do not guess names or technical terms. Keep a meaningful uncertain fragment marked briefly as `[听不清]` or `[unclear]`; omit it only when it carries no usable information.
- Remove transcription noise: filler words, stutters, abandoned starts, accidental duplicate lines, caption artifacts, and repeated claims that add nothing.
- Turn fragmented speech into natural written sentences while retaining the source's level of formality and personality. Preserve first-person wording when it belongs to the speaker; do not manufacture a new narrator or inject casual slang.
- Delete generic AI scaffolding such as “值得注意的是”, “综上所述”, “让我们来看看”, “在当今…时代”, empty importance claims, fake `不是 A 而是 B` contrasts, self-answered rhetorical questions, forced metaphors, and repetitive connectors. Direct source language is allowed even when it matches one of these patterns; edit only model-added or clearly redundant framing.
- Organize around the material actually present. Use short paragraphs and descriptive section headings for genuine topic changes. Use bullets or numbering only for real parallel items, rankings, steps, or checklists. Keep speaker labels only when attribution between multiple speakers matters.
- Do not force every note into a fixed “overview / key points / limitations / conclusion” template. Start with the substance, keep sections proportional to their importance, and stop when the source stops.
- Keep the body self-contained and useful. Do not include the source URL, processing notes, an AI-quality report, editing statistics, or a second title in the body.
