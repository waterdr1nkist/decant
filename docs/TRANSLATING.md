# Translating Decant

Decant speaks 15 languages. The translations were drafted by an AI and haven't all been read by people who speak the language, so
**corrections are very welcome**, even a single word.

## Fix something

Open your language's file in [`src/lang`](../src/lang), such as `de.json`. The English is on the left and the translation on the right:

```json
"Save clip (last {})": "Clip speichern (letzte {})"
```

Change only the right side, and open a pull request.

- `{}` is where a name, number or size goes. Keep every one. If your language needs them in another order, write `{1}` and `{2}`.
- Keep `<b>` and `</b>` around the same words.
- Some entries have several forms, one for each way your language counts: `{ "one": "{} Datei", "other": "{} Dateien" }`.
  With two numbers, as in "Saving 1 of 5 photos", add `"by": 2` if the form goes by the second one.
- Short is good. Names of tools in the sidebar have room for about 18 letters.
- Use the word Windows uses, where there is one.

## Check it

```
npm run words
```

lists anything missing, no longer used, or with a `{}` or `<b>` lost. `npm run words de` lists what's missing in one language.

## Add a language

1. Add its code and its own name to `LANGUAGES` in `src/lang/index.svelte.ts`.
2. Make `src/lang/<code>.json`. `npm run words -- --all` lists everything there is to translate.
3. If it's read from right to left, check its code is in `RTL` in the same file. The layout turns round by itself.
4. Run `npm run dev`, pick it in Settings, and look through every page with the window as small as it goes.

Anything without a translation is shown in English, so a half-finished file is fine to start with. Phrases that are the same
everywhere, such as MP4, are listed in `src/lang/same.txt`.

## How it works

There are no keys to invent. English is written straight into the pages, and `src/lang/wrap.js` finds it when Decant is built. So write
whole sentences: `{n} files converted` can be translated, but a sentence put together from pieces can't.
