# Typography and colour systems for Vietnamese-language graphic design (Google Fonts / OFL only), 2025–2026

Research date: 2026-12-18.

**How this was verified.** I did not rely on blog lists. I downloaded the live Google Fonts family metadata ([fonts.google.com/metadata/fonts](https://fonts.google.com/metadata/fonts)), which lists 1,961 families, 522 of them with a `vietnamese` subset. For about 95 candidate families I then downloaded the actual regular TTF from the Google Fonts CSS2 API ([developers.google.com/fonts/docs/css2](https://developers.google.com/fonts/docs/css2)) and checked it with fontTools:
- (a) whether all 134 Vietnamese vowel+tone letters plus Đ/đ are in the cmap ("missing");
- (b) the tallest stacked capital (Ễ Ẫ Ẩ Ấ Ậ Ặ Ỗ Ổ Ở Ữ …) as `viet_ymax`, in em;
- (c) the deepest point of descenders and dot-below letters (ỵ ậ g p y ị), in em;
- (d) `need_lh`: the line-height at which the ink of two lines of mixed-case Vietnamese starts to touch;
- (e) the font's default line spacing (`normal_lh`) and ascender;
- (f) `stack`: the height of the mark on Ẩ above cap-height, divided by the height of Â's circumflex. A value near 1.0–1.25 means the hook or acute sits *beside* the circumflex (the compact Vietnamese convention). A value near 1.8–2.3 means the marks are stacked vertically, which makes the letter tall.

All measurements below come from this run (regular/400 instance) and are cited as "[measured]", with the metadata URL as the source.

## Q1. Which Google Fonts families support Vietnamese well, what are their diacritic problems, and what line-height should Vietnamese use?

### Takeaway
Most of the popular families on the shortlist ship complete Vietnamese, but several fashionable 2023–2026 picks do **not**: Bebas Neue, Poppins, DM Sans, Instrument Serif/Sans, Lato, Sora, Outfit, Caveat, Jost, Fredoka, Syne, Bodoni Moda, Libre Baskerville, Abril Fatface, Archivo Black, Cinzel and others. Each of these is missing 80–102 Vietnamese letters, so browsers fall back to another font for those characters and the text renders as a patchwork of two fonts. In almost every Vietnamese-capable font, the stacked capitals (Ễ, Ẫ, Ặ) rise above the font's own ascender. Line-heights at or below about 1.2 therefore cause collisions and clipping in multi-line headings. Body text is safe at 1.5–1.6. Headings need roughly 1.25–1.45 depending on the font.

### Cited findings

**Vietnamese subset: verified (subset listed AND 0 missing Vietnamese letters in the TTF) [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts)
- **Sans / workhorse:** Be Vietnam Pro, Plus Jakarta Sans, Inter (+ Inter Tight), Montserrat, Roboto (+ Roboto Flex, Roboto Condensed), Lexend (+ Deca/Exa/Giga), Nunito, Nunito Sans, Quicksand, Noto Sans, Open Sans, Source Sans 3, IBM Plex Sans, Work Sans, Mulish, Raleway, Josefin Sans, Manrope, Archivo, Barlow (+ Condensed), Encode Sans, Public Sans, Hanken Grotesk, Mona Sans, Hubot Sans, Onest, Geologica, Commissioner, Signika, Exo 2, Kanit, Sarabun, Bai Jamjuree, Chakra Petch, Arsenal, Andika, Reddit Sans, Wix Madefor Display/Text, SUSE, Afacad Flux, Readex Pro, Inclusive Sans, Overpass, Chivo, Merriweather Sans, Cabin, Questrial.
- **Grotesque / trendy display sans:** Bricolage Grotesque, Space Grotesk, Unbounded, Familjen Grotesk, Anybody.
- **Condensed / display:** Anton, Oswald, League Gothic, Fjalla One, Big Shoulders, Saira (+ Condensed / Extra Condensed), Archivo Narrow, Alumni Sans, Dela Gothic One, Bungee (+ Inline/Shade/Spice), Paytone One, Alfa Slab One, Sigmar/Sigmar One, Bangers, Tektur, Honk, Nabla, Tilt Warp/Neon/Prism, Kablammo.
- **Serif:** Playfair Display, Playfair (variable, opsz 5–1200), Lora, Merriweather, Noto Serif, Noto Serif Display, Source Serif 4, Fraunces, Literata, Newsreader, EB Garamond, Cormorant / Cormorant Garamond, Crimson Pro, Alegreya, Spectral, Prata, Yeseva One, Bitter, Roboto Slab, Roboto Serif, Vollkorn, Petrona, Faustina, Brygada 1918, Piazzolla, Montagu Slab, IBM Plex Serif, Tinos, Charis SIL, Gentium Plus/Book Plus, Old Standard TT, Taviraj, Trirong, Pridi, Maitree.
- **Rounded / friendly:** Nunito, Quicksand, Baloo 2, Comfortaa, Varela Round, M PLUS Rounded 1c, Mali, Itim, KoHo, Kodchasan, Grandstander, Patrick Hand, Pangolin.
- **Script / handwriting:** Dancing Script, Pacifico, Lobster, Great Vibes, Alex Brush, Allura, Pinyon Script, Charm, Charmonman, Sriracha, Merienda, Amatic SC, Playball, Ballet. Many Robert Leuschke scripts also qualify: Bonheur Royale, Ephesis, Moon Dance, Updock, Imperial Script, Vujahday Script, Hurricane, Corinthia, Licorice, Comforter Brush, Water Brush, Splash, Ms Madi, Oooh Baby, Send Flowers and others.
- **Vietnamese-made (see Q2):** Be Vietnam Pro, Darker Grotesque, Phudu, Vina Sans, Viaoda Libre, Xanh Mono, Playwrite VN.

**No `vietnamese` subset on Google Fonts (do not use for Vietnamese text) [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts)
- Measured with a TTF check:
  - Bebas Neue: missing 92 of 134 letters
  - Poppins: missing 88
  - Instrument Serif: missing 96
  - DM Sans: missing 88
  - Lato: missing 102
  - Sora: missing 90
  - Outfit: missing 96
  - Caveat: missing 80
- Metadata only: Instrument Sans, DM Serif Display, Archivo Black, Fredoka, Lobster Two, Kalam, Bodoni Moda, Libre Baskerville, Abril Fatface, Shrikhand, Righteous, Titan One, Luckiest Guy, Permanent Marker, Shadows Into Light, Indie Flower, Satisfy, Sacramento, Parisienne, Cookie, Courgette, Kaushan Script, Yellowtail, Handlee, Jost, Urbanist, Figtree, Golos Text, Rubik, Schibsted Grotesk, Gloock, Young Serif, Cinzel, Marcellus, Tenor Sans, Italiana, Forum, Gilda Display, Syne, Albert Sans, Red Hat Display/Text, Atkinson Hyperlegible (+ Next), Ubuntu, PT Sans/Serif, Teko, Antonio, Pathway Gothic One, Sofia Sans (all widths), Funnel Display/Sans, Host Grotesk, Parkinsans, Radio Canada Big, Gabarito, Besley, Spline Sans, Kumbh Sans, Lilita One, Chewy, Bagel Fat One, Orbitron, Audiowide, Michroma.
- **Bebas Neue replacements** (all verified Vietnamese): League Gothic, Anton, Oswald, Big Shoulders, Barlow Condensed, Saira Condensed, Fjalla One, Vina Sans.

**Special case: Playwrite VN.** Its metadata subset list is only `menu`, and the CSS API serves a single `/* fallback */` file with no unicode-range. Its `primaryLanguage` is `vi_Latn`, though, and the TTF has 0 missing Vietnamese letters. It is a Vietnamese school-handwriting model by TypeTogether [measured] — [GF metadata](https://fonts.google.com/metadata/fonts). Its metrics are extreme: cap height 1.26 em and default line-height 2.51 [measured]. That makes it a decorative/educational face only.

**Stacked marks exceed the ascender (clipping risk) [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts). `viet_ymax` > ascender in most families:

| Family | viet_ymax | ascender | need_lh | normal_lh | stack |
|---|---|---|---|---|---|
| Be Vietnam Pro | 1.199 | 1.000 | 1.43 | 1.26 | 1.87 |
| Plus Jakarta Sans | 1.189 | 1.038 | 1.41 | 1.26 | 1.47 |
| Inter | 1.105 | 0.969 | 1.32 | 1.21 | — |
| Montserrat | 0.994 | 0.968 | 1.19 | 1.22 | — |
| Roboto | 1.032 | 0.928 | 1.28 | 1.17 | — |
| Lexend | 1.07 | — | 1.30 | — | — |
| Quicksand | — | — | 1.34 | — | — |
| Playfair Display | 1.156 | — | 1.34 | 1.33 | — |
| Lora | — | — | 1.39 | — | — |
| Merriweather | 1.188 | — | 1.46 | 1.26 | — |
| Bricolage Grotesque | 1.135 | 0.93 | 1.48 | 1.20 | — |
| Space Grotesk | — | — | 1.32 | — | — |
| Anton | — | — | 1.53 | — | 1.09 |
| Oswald | — | — | 1.39 | — | — |
| Comfortaa | 1.264 | 0.881 | 1.50 | 1.11 | — |
| Fjalla One | 1.293 | — | 1.51 | — | 2.30 |
| Merienda | — | — | 1.75 | — | 2.20 |
| Pacifico | 1.478 | — | 1.94 | — | — |

Families whose ascender already covers the marks:
- Noto Sans/Serif and Open Sans: need_lh 1.29, normal 1.36
- Source Sans 3: 1.18 / 1.42
- Source Serif 4: 1.24 / 1.37
- Literata: 1.37 / 1.49
- Spectral: 1.29 / 1.52
- Mona Sans: 1.22 / 1.41
- Hanken Grotesk: 1.21 / 1.30
- Kanit: 1.21 / 1.50
- Phudu: 1.11 / 1.23
- Vina Sans: 1.18 / 1.22
- Viaoda Libre: 1.31 / 1.41
- Dela Gothic One: 1.43 / 1.45
- Roboto Slab: 1.25 / 1.32

**Uppercase-only Vietnamese headings (stacked capitals + dot-below on Ặ Ộ Ỵ) [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts). Ink span in em:

| Family | Ink span |
|---|---|
| Phudu | 1.11 |
| League Gothic | 1.17 |
| Vina Sans | 1.18 |
| Montserrat | 1.18 |
| Big Shoulders | 1.19 |
| Roboto Condensed | 1.20 |
| Saira Condensed | 1.22 |
| Archivo | 1.23 |
| Barlow Condensed | 1.26 |
| Inter | 1.31 |
| Bricolage Grotesque | 1.32 |
| Playfair Display | 1.34 |
| Dela Gothic One | 1.35 |
| Unbounded | 1.37 |
| Oswald | 1.38 |
| Plus Jakarta Sans | 1.38 |
| Anton | 1.41 |
| Be Vietnam Pro | 1.43 |
| Fjalla One | 1.50 |

**Mark placement style (`stack` ratio) [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts)
- **Compact, side-by-side hook/acute on the circumflex** (ratio ≤1.25): Lobster 1.00, Anton 1.09, Amatic SC 1.09, Onest 1.12, Manrope 1.22.
- **Tall vertical stacks** (ratio ≥1.9): Fjalla One 2.30, Merienda 2.20, Dela Gothic One 2.18, Alex Brush 2.15, Vina Sans 2.09, Andika 2.08, Bungee 2.04, Comfortaa 2.02, Playfair Display 1.99, Space Grotesk 1.99, Alfa Slab One 1.98, Archivo 1.97, Prata 1.97, Phudu 1.95, Bricolage 1.95, Spectral 1.94.

**Expert typographic guidance** — [Vietnamese Typography, Design Challenges](https://vietnamesetypography.com/design-challenges/)
- On mark position, Donny Trương writes: "Accents on the right are ideal for consistency and the natural flow of text," and "Accents on the top are more balanced, but might affect the leading."
- On capitals: "Accented capitals pose a challenge for leading because of the limit of space," and "The accents and their angle can be reduced to accommodate the letters."

**Fonts the same chapter cites as good examples** — [Vietnamese Typography, Design Challenges](https://vietnamesetypography.com/design-challenges/)
- Noto Serif: cleared accents and consistent horns.
- IBM Plex Sans: consistent horn shape and height.
- Source Sans: better horn spacing than Roboto.
- Paytone One: sturdy, striking marks.
- It shows Roboto's Black weight as having "odd mark size and position" (summarised by the fetch tool).
- It shows Playfair as restoring the dot on accented lowercase i.

**Long-form criteria** — [Vietnamese Typography, Type Recommendations](https://vietnamesetypography.com/type-recommendations/). The book's recommendation list (46 typefaces) is chosen for "flexibility, legibility, readability, and versatility of both the letters and their diacritical marks". Almost all entries are commercial. The only Vietnamese designer listed, Dương Trần, appears there with commercial in-progress serifs (Lavishe, Thow), not his Google Fonts face Phudu.

**Why clipping happens: vertical metrics** — [Google Fonts guide: vertical metrics](https://googlefonts.github.io/gf-guide/metrics.html)
- Google's own vertical-metrics guide says that if clipping is unacceptable, winAscent should be set to the font's yMax.
- When Vietnamese is added, it says "The Win values simply need to reflect the new yMin and yMax values".
- In other words, clipping is a known, metrics-driven issue.
- Typedrawers practitioners describe the tension: raising metrics loosens Latin line spacing, while tightening them clips Vietnamese — [Typedrawers: Vietnamese diacritic ascender adjustments](https://typedrawers.com/discussion/comment/32661).

### Inferences

**Line-height rules for the AI assistant** (derived from the measurements above):
- **Body text (14–20 px):** 1.5–1.65 for every listed family. No collisions occur, because need_lh is never above 1.53, except in Pacifico, Merienda, Charm, Sigmar and Playwrite VN, which should never be used for body text.
- **Mixed-case multi-line headings:** use `max(1.2, need_lh − 0.1)`. Lowercase descenders rarely sit directly under stacked capitals, so a little less than need_lh is acceptable.
  - 1.15–1.2 works for Montserrat, Source Sans 3, Mona Sans, Hanken Grotesk, Phudu and Vina Sans.
  - 1.25–1.3 for Inter, Roboto, Lexend and Noto.
  - 1.35 or more for Be Vietnam Pro, Plus Jakarta Sans, Merriweather, Bricolage Grotesque, Anton, Fjalla One and Comfortaa.
- **ALL-CAPS display (posters, banners):** set line-height at or above the caps-only ink span from the table above. Condensed poster faces with low spans (League Gothic 1.17, Big Shoulders 1.19, Phudu 1.11, Vina Sans 1.18) are the best choice for tight, stacked Vietnamese poster headlines. Anton needs about 1.4 despite its compact marks, because its caps are tall (0.86 em).
- **Clipping guard:** whenever a heading uses `overflow:hidden`, `-webkit-line-clamp`, `background-clip:text` (gradient text) or tight boxes, add about `padding-block-start: 0.15–0.25em`, because viet_ymax exceeds the ascender in most fonts.
- **Prefer compact marks** for very large Vietnamese headlines where vertical space is limited: Anton, Onest, Manrope, Montserrat (ink span 1.18), Lobster. Avoid tall-stack families (Fjalla One, Dela Gothic One, Comfortaa, Bungee) when the leading is tight.

**Specific recommendations:**
- Do not recommend Poppins, DM Sans, Bebas Neue, Lato, Outfit, Sora, Instrument Serif, Caveat, Jost or Figtree for Vietnamese, even though they are common in Western "2025 trend" lists.
- Mapping:
  - Poppins → Plus Jakarta Sans / Lexend / Montserrat
  - DM Sans → Inter / Manrope / Hanken Grotesk
  - Bebas Neue → League Gothic / Big Shoulders / Anton
  - Instrument Serif → Fraunces / Playfair / Newsreader
  - Caveat → Patrick Hand / Pangolin / Mali

### Gaps
- Glyph *quality* was measured only geometrically: coverage, height and stack style. I did not visually inspect mark weight or collisions with adjacent letters per font. "Quality" beyond the measured metrics is not verified for most families.
- Measurements used the regular/400 instance only. Black weights can behave differently; Vietnamese Typography flags Roboto Black.
- I found no authoritative published "recommended line-height for Vietnamese" number. The values above are derived from my own measurements.
- Inter (Google Fonts build) and Big Shoulders (renamed from Big Shoulders Display/Text; those old names are no longer in metadata) were verified only in their current form.

## Q2. Vietnamese-designed open fonts on Google Fonts

### Takeaway
Seven Google Fonts families are verifiably Vietnamese-made or Vietnam-specific: Be Vietnam Pro, Darker Grotesque, Phudu, Vina Sans, Viaoda Libre, Xanh Mono and Playwrite VN. All have full Vietnamese coverage.

### Cited findings

- **Be Vietnam Pro**
  - Credits and format: Lâm Bảo, Tony Le and ViệtAnh Nguyễn; added 2021-06-13; static with no variable axes; 9 weights 100–900 plus italics (18 files) [measured] — [GF metadata](https://fonts.google.com/metadata/fonts).
  - Ranked #99 in Google Fonts popularity [measured] — [GF metadata](https://fonts.google.com/metadata/fonts).
  - Described as a neo-grotesk "for tech companies and startups" with refined Vietnamese letterforms and "diacritics adaptive forms" — [Fontsource](https://fontsource.org/fonts/be-vietnam-pro/about); [Figma fonts](https://www.figma.com/fonts/be-vietnam-pro/).
  - Its predecessor, Be Vietnam (2019), was by Gabriel Lam and Vietanh Nguyen. Gabriel Lam / Gia Bảo Lâm is a Toronto-based art director — [Luc Devroye: Vietnam](https://luc.devroye.org/vietnam.html).
- **Darker Grotesque:** Gabriel Lam and ViệtAnh Nguyễn, 2019; variable wght 300–900 [measured] — [GF metadata](https://fonts.google.com/metadata/fonts). Devroye describes it as a "contemporary grotesque" in 14 styles — [Luc Devroye](https://luc.devroye.org/vietnam.html). It has a very small cap height (0.563 em), so it reads small for its size [measured].
- **Viaoda Libre:** by Gydient (Giang Nguyễn) with ViệtAnh Nguyễn, 2019/2020; display serif "Inspired by Vietnamese cultural symbolism"; single weight — [Luc Devroye](https://luc.devroye.org/vietnam.html); [GF metadata](https://fonts.google.com/metadata/fonts).
- **Phudu:** by Dương Trần; added 2023-01-30; variable wght 300–900; Display category [measured] — [GF metadata](https://fonts.google.com/metadata/fonts). Has the lowest caps-only ink span of all fonts measured (1.11 em) [measured]. I could not retrieve its description: the specimen "about" page returned no text.
- **Vina Sans:** by Nguyen Type (founded 2020 by Andree Nguyen); added 2023-03-15; single weight 400; "inspired by the letters on street signs, flyers, and posters found throughout Vietnam" — a chunky retro display face — [Fontsource: Vina Sans](https://fontsource.org/fonts/vina-sans/about); [GF metadata](https://fonts.google.com/metadata/fonts).
- **Xanh Mono:** by Yellow Type, Lâm Bảo and Duy Dao; added 2020-08-10; monospace with a serif feel; regular + italic [measured] — [GF metadata](https://fonts.google.com/metadata/fonts).
- **Playwrite VN (+ Playwrite VN Guides):** by TypeTogether (Veronika Burian, José Scaglione); primaryLanguage `vi_Latn`; a model of Vietnamese school handwriting; not a Vietnamese designer [measured] — [GF metadata](https://fonts.google.com/metadata/fonts).
- **Vietnamese extensions by Vietnamese engineers in non-Vietnamese families:** ViệtAnh Nguyễn was the type engineer on Viaoda Libre — [Luc Devroye](https://luc.devroye.org/vietnam.html). Montserrat's Vietnamese extension work is credited to the Montserrat team, including Jacques Le Bailly, who is not Vietnamese [GF metadata].

### Inferences
- For a "made in Vietnam" story (local brands, culture, tourism, Tết), the AI can default to:
  - Be Vietnam Pro for UI and body;
  - Vina Sans or Phudu for street-style poster headlines;
  - Viaoda Libre for cultural or heritage display.
- Be Vietnam Pro's stacked marks are tall (stack ratio 1.87, need_lh 1.43). Give it at least 1.35 line-height in headings.

### Gaps
- Phudu's design rationale and Xanh Mono's background were not retrieved.
- Other Vietnamese contributors whose names do not appear in the designer metadata could have been missed. Detection used name matching.
- Nothing found on Behance VN community preferences beyond these fonts.

## Q3. Pairing recipes by use case, and variable axes worth using

### Takeaway
The recipes below use only families verified in Q1. They pair a display face with clear personality and a high-coverage, metric-safe text face (Be Vietnam Pro, Inter, Noto, Source, Lexend, Nunito). Variable axes that actually matter: `opsz` (Inter, Fraunces, Newsreader, Literata, Playfair, Bricolage), `wdth` (Roboto, Archivo, Bricolage, Mona Sans, Noto, Saira, Anybody), and the novelty axes SOFT/WONK (Fraunces) and MORF/SHLN (Honk, Kablammo).

### Cited findings

**Axes available on Google Fonts [measured]** — [GF metadata](https://fonts.google.com/metadata/fonts)

| Family | Axes |
|---|---|
| Inter | opsz 14–32, wght 100–900 |
| Roboto | wdth 75–100, wght |
| Roboto Flex | GRAD, opsz 8–144, wdth 25–151, wght 100–1000, slnt, XTRA… |
| Bricolage Grotesque | opsz 12–96, wdth 75–100, wght 200–800 |
| Fraunces | SOFT 0–100, WONK 0–1, opsz 9–144, wght 100–900 |
| Playfair | opsz 5–1200, wdth 87.5–112.5, wght 300–900 |
| Merriweather | opsz 18–144, wdth 87–112, wght 300–900 |
| Newsreader | opsz 6–72 |
| Literata | opsz 7–72 |
| Source Serif 4 | opsz 8–60 |
| Archivo | wdth 62–125 |
| Mona Sans / Hubot Sans | wdth 75–125 |
| Saira | wdth 50–125 |
| Anybody | wdth 50–150 |
| Nunito Sans | opsz, wdth, YTLC |
| Noto Sans/Serif | wdth 62.5–100 |
| Geologica | CRSV, SHRP, slnt |
| Commissioner | FLAR, VOLM, slnt |
| Big Shoulders | opsz, wght |
| Phudu | wght |
| League Gothic | wdth 75–100 |

Static only (no variable axes): Be Vietnam Pro, Anton, Vina Sans, Viaoda Libre, Lobster, Pacifico.

**CSS2 API axis-range syntax** — [Google Fonts CSS2 API](https://developers.google.com/fonts/docs/css2)
- `family=Crimson+Pro:wght@200..900`
- `ital,wght@0,200..900;1,700`
- Axis tags are listed alphabetically.

### Inferences
These are pairing recipes (display / text) with rationale. All fonts are verified Vietnamese. "LH" is the suggested heading line-height from Q1.

- **Corporate / B2B / tech**
  - Plus Jakarta Sans 700 / Inter 400. Geometric-friendly headline with a neutral, highly legible text face. LH 1.3–1.35.
  - Alternative: Be Vietnam Pro 600–700 / Be Vietnam Pro 400 as a single family, if a local touch is wanted.
  - Alternative: Manrope / Inter. Manrope's compact marks suit dense dashboards.
- **Finance / government / formal**
  - Noto Serif (headings) + Noto Sans (body). Both ascenders already cover stacked marks (no clipping), they have a wdth axis for tables, and Vietnamese Typography praises Noto Serif's Vietnamese.
  - For administrative documents that must look like Times New Roman, use Tinos (Vietnamese verified). **Not verified this session:** that Tinos is metric-compatible with Times New Roman, and the exact Nghị định 30/2020 font clause (see Gaps).
- **Education**
  - Lexend (headings and body). Lexend was designed for reading fluency, and its weights run 100–900. **Not verified this session:** the reading-research claims behind Lexend.
  - Friendlier alternative: Nunito 800 / Nunito 400.
  - For primary-school worksheets, add Playwrite VN for handwriting-model text, or Andika (SIL, a literacy-oriented sans with Vietnamese).
- **Food & beverage**
  - Playful: Pacifico or Lobster for the logo/name + Nunito or Quicksand for body. Pacifico needs line-height ≥1.9 and should only be used on single lines.
  - Street-food / retro: Vina Sans (headline) + Be Vietnam Pro.
  - Premium café: Fraunces (SOFT 50–100, opsz high) + Work Sans or Inter.
- **Festive / Tết**
  - Formal-festive: Playfair Display or Prata (headline) + Be Vietnam Pro.
  - Calligraphic accent: Dancing Script (need_lh 1.28) or Great Vibes for "Chúc Mừng Năm Mới".
  - Bold banner (băng rôn): Anton or League Gothic in caps, LH ≥ the caps-only ink span (Anton 1.41, League Gothic 1.17).
  - Avoid tall-stack faces for tight multi-line caps.
- **Luxury / beauty / real estate**
  - Cormorant Garamond (light, display sizes; need_lh 1.16, compact) or Playfair (opsz high) + Montserrat 300–400 tracked uppercase, or Manrope.
  - Script accent: Pinyon Script / Alex Brush.
  - Avoid Bodoni Moda, Cinzel and Gilda Display, which have no Vietnamese.
- **Youth / Gen Z / creator**
  - Bricolage Grotesque (wdth 75 / opsz 96, heavy) or Unbounded / Dela Gothic One + Space Grotesk or Onest for body.
  - Novelty headline axes: Honk/Nabla/Kablammo (all verified Vietnamese), limited to 1–3 words.
  - Hand-drawn accents: Patrick Hand / Pangolin.
- **Editorial / long-form / reports**
  - Newsreader or Literata (opsz auto) for body; Fraunces or Playfair for display; Inter for captions.
- **Culture / heritage / tourism**
  - Viaoda Libre (display) + Be Vietnam Pro or Noto Serif.
  - Alternative: Phudu (posters) + Be Vietnam Pro.

**Axis usage tips:**
- Set `font-optical-sizing:auto`, which is the default. With opsz fonts (Inter, Fraunces, Playfair, Newsreader, Literata, Source Serif 4, Bricolage), display sizes then get tighter, higher-contrast forms automatically.
- Use `wdth` to fit long Vietnamese headlines on banners. Vietnamese words are short, but multiple marks raise visual density, so narrowing is often preferable to shrinking.

### Gaps
- No sourced, published Vietnamese-specific pairing guides were found. The pairings above are expert inference built on verified coverage and metric data.
- Not verified this session: Lexend's readability claims, and whether Tinos is metric-compatible with Times New Roman.
- Not verified: the exact Nghị định 30/2020/NĐ-CP font clause (believed to be Times New Roman, Unicode TCVN 6909:2001).

## Q4. Colour: 2025–2026(–2027) trend colours, palette rules, contrast standards, Vietnamese cultural colours, sector palettes

### Takeaway
The trend arc runs from neutral to restorative blue-green:
- Pantone 2025: Mocha Mousse 17-1230 (#A47864).
- Pantone 2026: Cloud Dancer 11-4201, the first white ever chosen.
- Pantone 2027: Aqua Splash 14-4812, announced 2026-12-01.
- WGSN × Coloro: Transformative Teal 092-37-14 for 2026 and Luminous Blue 125-28-38 for 2027.

For contrast, use WCAG 2.2 ratios as the compliance floor and APCA Lc as the perceptual check. In Vietnam, red and gold signal luck and Tết, and white is associated with mourning.

### Cited findings

**Pantone colours of the year**
- **2025, Mocha Mousse 17-1230 TCX:** screen approximation #A47864, RGB 164/120/100 — [pantonecolors.net](https://pantonecolors.net/pantone-color-of-the-year/2025/); [Pantone color finder](https://www.pantone.com/color-finder/17-1230-TCX).
- **2026, Cloud Dancer 11-4201:**
  - announced 2025-12-04; described as "a billowy white imbued with a feeling of serenity" and "a conscious statement of simplification" — [Pantone press release](https://www.pantone.com/articles/press-releases/pantone-announces-color-of-the-year-2026-cloud-dancer);
  - the first white Pantone has ever chosen — [NPR](https://www.npr.org/2025/12/04/nx-s1-5632651/pantones-color-of-the-year-2026-white).
- **2027, Aqua Splash 14-4812:**
  - announced 1 December 2026; a blue-green "hydrating aqua shade"; suggested as a focal point against dark backgrounds on screen, and with metallics in print — [Creative Boom](https://www.creativeboom.com/news/pantones-colour-of-the-year-for-2027/);
  - framed as a counterweight to screen culture and AI — [Dezeen](https://www.dezeen.com/?p=2390397); [FashionUnited](https://fashionunited.com/news/fashion/what-is-pantones-color-of-the-year-2027-meet-aqua-splash/2026120176035);
  - Pantone's page lists 14-4812 TCX but gives no hex — [Pantone Connect](https://www.pantone.com/connect/14-4812-TCX).

**WGSN × Coloro**
- **2026 Colour of the Year: Transformative Teal, 092-37-14.** WGSN calls it cooling, calming and restorative — [WGSN blog](https://www.wgsn.com/en/blogs/colour-year-2026-transformative-teal); [MR Magazine](https://mr-mag.com/wgsn-and-coloro-announce-colour-of-the-year-2026-transformative-teal-and-the-key-colours-for-a-w-26-27).
- **2027 Colour of the Year: Luminous Blue, 125-28-38.**
  - announced 2025-04-29 — [WGSN press release](https://www.wgsn.com/en/wgsn/press/press-releases/wgsn-and-coloro-reveal-colour-year-2027-luminous-blue-and-s/s-27-key); [FashionUnited](https://fashionunited.com/news/fashion/wgsn-and-coloro-name-luminous-blue-colour-of-the-year-2027/2025042965718);
  - S/S 27 key colours: Luminous Blue, Energy Orange, Pop Pink, Meadowland Green, Clay — same sources.

**Contrast standards**
- **APCA Bronze thresholds:**
  - Lc 90 "Preferred for body text"
  - Lc 75 "Minimum for body text (>18px)"
  - Lc 60 "Medium (>24px) fluent text"
  - Lc 45 "Large (>36px) fluent text, or subfluent text minimum"
  - Lc 30 "Minimum for any sub-fluent or spot text"
  - Lc 15 "Invisibility point"
  - Source: [APCA introduction (Myndex)](https://github.com/Myndex/apca-introduction).
- **WCAG 2 vs APCA:** roughly Lc 45 ≈ 3:1, Lc 60 ≈ 4.5:1, Lc 75 ≈ 7:1. WCAG 3 is not yet a recommendation — [W3C APCA model wiki](https://www.w3.org/WAI/GL/task-forces/silver/wiki/Visual_Contrast_of_Text_Subgroup/APCA_model); [Myndex WhyAPCA](https://www.github.com/Myndex/SAPC-APCA/blob/master/documentation/WhyAPCA.md).

**OKLCH palette generation**
- OKLCH lightness is perceptually uniform and well suited to palette generation; Tailwind v4 and Radix tooling use it — [Evil Martians](https://evilmartians.com/chronicles/oklch-in-css-why-quit-rgb-hsl); [Hackernoon](https://hackernoon.com/why-hsl-is-broken-for-design-systems-and-how-oklch-fixes-it).
- **Counterpoint:** OKLCH lightness does not predict contrast, and HCT tone (CIE L*) is proposed instead — [UX Collective](https://uxdesign.cc/stop-using-oklch-lightness-for-your-color-scale-02025deca49d). Another guide finds OKLCH and HCT nearly indistinguishable for typical design-system use — [hexdocs color palettes](https://hexdocs.pm/color/palettes.html).
- Canonical's palette generator is APCA-inspired — [Ubuntu blog](https://ubuntu.com/blog/generating-color-palettes-for-design-systems-inspired-by-apca).

**Vietnamese cultural colours** (sources are mostly popular articles, not academic)
- **Red:** luck and happiness; used for lì xì envelopes, câu đối, wedding clothes and lanterns — [Hoàng Hà Mobile: ý nghĩa màu đỏ](https://hoanghamobile.com/tin-tuc/y-nghia-mau-do/). A lexicology study notes red is favoured in both Vietnamese and Chinese culture — [VJOL Từ điển học](https://vjol.info.vn/tudienhoc/article/download/130354/107038).
- **Yellow/gold:** royalty and nobility. At Tết it appears through hoa mai, lì xì and red câu đối with gold borders, expressing wishes for prosperity — [Hoàng Hà Mobile: ý nghĩa màu vàng](https://hoanghamobile.com/tin-tuc/y-nghia-mau-vang/).
- **White:** the colour of mourning in several East Asian cultures; relatives of the deceased wear white, including khăn tang — [Hoàng Hà Mobile: màu trắng](https://hoanghamobile.com/tin-tuc/y-nghia-mau-trang/); [Sun Getaways](https://sungetawaystravel.com/?p=54091).
- **Traditional weddings:** Nguyễn-era bridal áo cưới were layered in pink, blue and an outer black; Huế brides wore a red layer under indigo — [Wikipedia: Vietnamese wedding](https://wikipedia.com/wiki/Vietnamese_wedding).

### Inferences

**Trend palettes** (hex values are my approximations unless marked):
- **"Mocha Mousse warm neutral" (2025):** #A47864 (sourced), cream #F3EDE4, espresso #3B2A22, sage accent #9CAF88. Suits F&B, cafés, beauty.
- **"Cloud Dancer minimal" (2026):** an off-white base around #F0EEE9 (approximation; not confirmed), ink #1E1E1E, one saturated accent. Pantone itself positions it as a contrast colour that lets other hues stand out.
- **"Restorative blue-green" (2026–2027):** Transformative Teal (deep teal; WGSN calls it an "alternative dark") with an aqua highlight in the Aqua Splash family, plus Luminous Blue. Works for wellness, tech, education and tourism (sea, Hạ Long, Phú Quốc).
- **"Energetic S/S 27":** Energy Orange + Pop Pink + Luminous Blue on Clay or neutral. Suits youth / Gen Z.

**Palette generation rules for the assistant:**
- **60-30-10 (neutral / secondary / accent):** a widely used interior and graphic-design heuristic. I did not find a primary source for it this session.
- **Build ramps in OKLCH:** hold H constant, vary L in steps (e.g. 0.97 → 0.25), and reduce C at the extremes to stay inside the sRGB gamut. Then *verify* each text/background pair with WCAG 2.2 contrast (4.5:1 body, 3:1 large text ≥24 px or ≥18.66 px bold, 3:1 UI) and APCA (Lc 75+ body, Lc 60 for ≥24 px, Lc 45 for ≥36 px headlines).
- **Account for marks at small sizes:** Vietnamese tone marks are thin, small strokes. At body sizes, aim for the stricter end (Lc 75–90 / ≥7:1), because marks such as the hỏi hook and ngã tilde lose legibility first at low contrast.

**Culture-aware rules:**
- **Tết / festive:** red family (#C8102E to #D72631) + gold (#F2B705 / #D4A017) + an optional peach-blossom pink (hoa đào) for the North or apricot-blossom yellow (hoa mai) for the South. Use cream rather than pure white as the base.
- **Weddings:** red + gold remains the norm (song hỷ motif), and pastel/blush is a modern alternative.
- **Funerals / memorials:** white/off-white + black/grey. Avoid festive red.
- **Avoid unintended mourning signals:** don't use predominantly white-and-black layouts with white headbands or chrysanthemum imagery for celebratory content.
- **Government / formal:** red + yellow, echoing the national flag (cờ đỏ sao vàng), with navy, on white. Keep it sober: one red, used sparingly.

**Sector starting palettes:**
- Corporate: navy #0B2545 + blue #1D4ED8 + grey neutrals.
- Education: blue/teal + warm yellow accent.
- F&B: warm reds, oranges, browns, mocha.
- Luxury: black / ivory / champagne gold, or deep green + gold.
- Health: teal / aqua (on trend in 2026–27).
- Youth: high-chroma orange, pink and electric blue.

### Gaps
- No official hex values were found for Cloud Dancer or Aqua Splash. Pantone states that its on-screen colours are simulations.
- I found no authoritative academic or industry source on Vietnamese colour symbolism in design specifically. Cultural claims rest on popular Vietnamese articles and general references.
- Regional differences (North/South, Huế) in wedding and funeral colours are under-sourced.
- No Vietnam-specific trend forecast was found (e.g. a WGSN Vietnam edition or a local agency colour report).
- The 60-30-10 rule and the "Tết hoa đào vs hoa mai" colour mapping are not sourced in this session.

## Q5. Practical CSS: loading, subsetting, font-display, uppercase letter-spacing

### Takeaway
Use the CSS2 API with `display=swap` (or `optional` for body text). Google automatically splits each family into unicode-range subsets, including a dedicated `/* vietnamese */` block, so no `&subset=` parameter is needed. Use `text=` only for fixed strings such as logos and headlines.

### Cited findings
- **`display=` values:** auto | block | swap | fallback | optional; the default is `auto` — [CSS2 API docs](https://developers.google.com/fonts/docs/css2).
- **`text=`:**
  - returns a font with only the listed characters ("up to 90%" smaller);
  - must be URL-encoded (UTF-8);
  - can be given once per URL and applies to all families in the request;
  - the docs do not mention `&subset=`.
  - Source: [CSS2 API docs](https://developers.google.com/fonts/docs/css2).
- **Automatic Vietnamese subset (observed in the live CSS2 response for Be Vietnam Pro):**
  - The response contains a `/* vietnamese */` @font-face with `unicode-range: U+0102-0103, U+0110-0111, U+0128-0129, U+0168-0169, U+01A0-01A1, U+01AF-01B0, U+0300-0301, U+0303-0304, U+0308-0309, U+0323, U+0329, U+1EA0-1EF9, U+20AB`.
  - Families without Vietnamese (e.g. Bebas Neue) return only `latin` and `latin-ext` blocks.
  - Source: [observed: fonts.googleapis.com/css2](https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:wght@400;700&display=swap).
- **Precomposed vs combining characters:** the Vietnamese range covers precomposed U+1EA0–1EF9 *and* combining marks U+0300/0301/0303/0309/0323. Text typed in decomposed (NFD) form therefore still loads the Vietnamese file — [same observation](https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:wght@400;700&display=swap).

### Inferences

**Recommended snippet:**

```html
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Be+Vietnam+Pro:ital,wght@0,400;0,600;0,800;1,400&family=Fraunces:opsz,wght@9..144,300..900&display=swap" rel="stylesheet">
```

**Body text:**

```css
:root{ font-family:"Be Vietnam Pro",system-ui,sans-serif; line-height:1.6; }
```

**Headings:**

```css
h1,h2{ line-height:1.3; text-wrap:balance; }
```

Adjust line-height per font using the Q1 table.

**Uppercase Vietnamese:**

```css
.caps{ text-transform:uppercase; letter-spacing:.02em–.08em; line-height:≥ caps-only ink span; }
```

- Uppercase Vietnamese has many stacked marks. Moderate tracking keeps marks on adjacent letters (e.g. ẤẦ) from crowding, which matches Vietnamese Typography's rule that "marks must not collide with adjacent letters".
- Avoid negative tracking on Vietnamese caps.
- For CSS `text-transform:uppercase`, set `lang="vi"` on the page so case mapping and hyphenation are locale-correct.

**Offline / packaged decks (OpenDeck):**
- Self-host the TTF/WOFF2 files from Google Fonts. The OFL permits this.
- Keep the Vietnamese subset, or the full file. Never subset to `latin` only.
- If you subset with fontTools/pyftsubset, include U+0300–0323 combining marks plus U+1EA0–1EF9, U+0102/0103, U+0110/0111, U+0128/0129, U+0168/0169, U+01A0/01A1, U+01AF/01B0 and U+20AB (₫).

**Fallback stack:** put a Vietnamese-capable system fallback in the stack (e.g. "Noto Sans", Arial) so that a missing glyph doesn't drop into a mismatched serif.

**Dynamic content:** use `text=` only for static strings such as a logo or a single headline. For user-editable slides it is dangerous, because any new character falls back to another font.

### Gaps
- No official Google statement on `&subset=` deprecation was retrieved. The automatic unicode-range behaviour was confirmed only by observation.
- No sourced numeric recommendation for letter-spacing of Vietnamese caps was found. The values above are inference.
