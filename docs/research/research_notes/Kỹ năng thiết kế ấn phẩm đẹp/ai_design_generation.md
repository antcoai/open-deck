# How AI design tools and LLM systems produce high-quality, varied graphic designs and web pages

Scope: architectures and techniques that improve the quality and variety of LLM-generated designs, to inform a "design skill" for an assistant that writes HTML/CSS graphics (banners, posters, social posts, landing pages). Research was done December 2026. Each section separates what is documented from what is inferred.

## 1. How commercial tools structure generation (Canva, Adobe Express, Gamma, Figma Make, v0, Claude/Anthropic)

### Takeaway
The documented commercial tools mostly do not generate free-form designs from nothing. They work from a constrained library (templates, fixed layout sets, design-system kits, a shadcn/Tailwind stack) and add brand kits or theme tokens on top. Canva and Adobe have since moved to their own "design models" that output layered, editable designs, but neither has published how those models work. Anthropic is the main public exception: it documents its approach as from-scratch HTML steered by a short aesthetic prompt (a Skill), aimed at "distributional convergence."

### Cited Findings
**Canva**
- Magic Design starts from a text query or a photo and "auto-generates templates" that fit the description. Users then pick a theme or style and click "See Results" to get a new set of templates. This is template retrieval and adaptation, not blank-canvas generation. — [Canva Help: Use Magic Design](https://www.canva.com/help/use-magic-design/)
- A third-party guide says Magic Design returns up to 8 template options. — [Shopify blog: how to use Canva AI](https://www.shopify.com/blog/how-to-use-canva-ai) (secondary)
- In October 2025 Canva launched its own "Canva Design Model." It is trained on Canva design elements and outputs layered, editable objects rather than flat images. Canva says it "understands design logic, orchestrates layout." — [TechCrunch, 30 Oct 2025](https://techcrunch.com/2025/10/30/canva-launches-its-own-design-model-adds-new-ai-features-to-the-platform/); [BusinessWire: Canva Launches Creative Operating System](https://businesswire.com/news/home/20251030695119/en/Canva-Launches-Creative-Operating-System)
- Canva AI 2.0 (Canva Create, April 2026) runs on that Design Model, and its outputs "remain layered and fully editable." — [Canva newsroom: Canva AI 2.0](https://canva.com/newsroom/news/canva-create-2026-ai); [BusinessWire Apr 2026](https://www.businesswire.com/news/home/20260416696203/en)
- Commentary says the model is design-specific, not a general LLM, and works with design "on a layered and structured level." — [Diginomica](https://diginomica.com/how-canva-design-specific-foundation-model-edit-any-ai-generated-image)

**Adobe Express and Firefly**
- Text to Template: describe a design, choose one of several generated templates, then use "Edit template." The output is editable templates, not images. — [Adobe HelpX: Text to template](https://helpx.adobe.com/express/using/text-to-template.html)
- Text to Template runs on the "Firefly Design Model." — [Engadget](https://www.engadget.com/adobe-brings-more-generative-ai-features-to-express-160018288.html)
- "Extract Brand (beta)" takes an uploaded PDF or images and pulls out brand voice, logos, fonts, colours and "creative standards." Brand kits can be referenced in the AI Assistant prompt so results use those fonts and colours. — [Adobe Express blog: MAX 2026 takeaways](https://www.adobe.com/express/learn/blog/takeaways-adobe-max-2026)
- Enterprise brand kits limit which colours and fonts a shared template may use, and templates can be locked. — [Adobe Express pricing](https://www.adobe.com/lt/express/pricing); [Adobe: scale on-brand content](https://business.adobe.com/products/express-business/scale-on-brand-content.html)

**Gamma**
- Card layouts come from a fixed set: "Card structure is constrained to the set of layout templates provided by Gamma." A Theme Editor controls colours, fonts, logo, card shape, shadow and border for the whole deck. Changing the theme restyles everything without touching the text or structure. The AI builds the structure (sections and layouts) first, then applies styling. — [Gamma guide: flexible layout customization](https://gamma.app/explore/content/guides/gamma-ai-presentation-tool-flexible-layout-customization-guide)
- The Gamma Agent (September 2025) makes broad design edits from natural-language chat. — same source

**Figma Make**
- "Make kits" import a published Figma library (components plus style context), npm packages, or both. Figma describes written guidelines as "critical" for reliable output. The workflow is to test the kit by prompting and checking for anything that deviates from the system. — [Figma Schema 2025 recap](https://www.figma.com/blog/schema-2025-design-systems-recap/); [Figma Help: bring style context from a library into Make](https://help.figma.com/hc/en-us/articles/33024539096471-Bring-style-context-from-a-Figma-Design-library-into-Figma-Make); [Figma dev docs: bring your design system package](https://developers.figma.com/docs/code/bring-your-design-system-package)
- Forum users report that Make ignored their attached library and fell back to "generic" components. This is anecdotal. — [Figma forum](https://forum.figma.com/suggest-a-feature-11/figma-make-not-using-my-library-components-42235/index1.html)

**Vercel v0**
- The default stack is Tailwind, shadcn/ui and Lucide icons, with Geist fonts and zinc/neutral tokens. — [skills.sh v0-dev](https://skills.sh/vercel-labs/vercel-plugin/v0-dev)
- Leaked or mirrored system prompts (not official, possibly stale) include hard rules: one primary brand colour, 2–3 neutrals, 1–2 accents, at most 5 colours in total; no prominent purple or violet unless requested; limited gradients; at most 2 font families. — [Mintlify mirror of v0 prompt](https://www.mintlify.com/x1xhlol/system-prompts-and-models-of-ai-tools/commercial/v0)
- Vercel's own prompting advice is to give product surface, context and constraints. — [Vercel blog: how to prompt v0](https://vercel.com/blog/how-to-prompt-v0)

**Anthropic (Claude Artifacts and the frontend-design skill)**
- The blog post "Improving frontend design through Skills" (12 Nov 2025) names the core problem "distributional convergence." Sampling follows the statistical centre of the training data, so unguided landing pages come out as "Inter fonts, purple gradients on white, and minimal animation." The fix is a roughly 400-token aesthetic prompt loaded as a Skill only for frontend tasks. — [Claude blog](https://claude.com/blog/improving-frontend-design-through-skills)
- The prompt is structured as problem context first, then one section per dimension (typography, colour/theme, motion, backgrounds), then an anti-convergence reminder. It should sit at the "right altitude": no hard-coded hex values, but not vague either. — same
- Concrete guidance in the post:
  - Avoid Inter, Roboto, Open Sans, Lato and system fonts. Suggested fonts are JetBrains Mono and Space Grotesk (code), Playfair Display and Crimson Pro (editorial), IBM Plex and Source Sans 3 (technical), and Bricolage Grotesque and Newsreader (distinctive).
  - Pair fonts with high contrast, use extreme weights (100/200 against 800/900) and make size jumps of 3× or more.
  - Use "dominant colors with sharp accents" through CSS variables, and borrow from IDE themes and cultural aesthetics.
  - Prefer one orchestrated page load with staggered `animation-delay` over scattered micro-interactions.
  - Give backgrounds atmosphere (layered gradients, patterns) instead of flat fills. — same
- Even with these rules, Claude re-converged on Space Grotesk, so the prompt added "think outside the box." Banning one default tends to produce a new default. — same
- Instructions about fonts alone seemed to lift other parts of the design too. This is a qualitative observation from before/after images. — same
- The current `frontend-design` SKILL.md in anthropics/skills has grown beyond the blog version. It now:
  - adds a two-pass process: first draft a compact token system (4–6 named hex colours, type roles, a layout concept with ASCII wireframes, principles), then review it for generic defaults, then build;
  - bans newer clichés, including cream with a terracotta accent, near-black with acid green or vermilion, and #111/#0B0B0B used as "black";
  - bans the SaaS card kit (identical rounded cards, one radius, soft shadow, gradient washes), middle-dot metadata strings, "WORD — fragment" labels, trailing arrows, single-word accents in headlines, all-caps eyebrow labels, and fade-up on every section;
  - says to "spend your boldness in one place," ground the design in the subject's industry and vernacular, review screenshots where possible, and treat copy as design (sentence case, specific verbs). — [anthropics/skills frontend-design SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)
- The companion `web-artifacts-builder` skill scaffolds React, Tailwind and shadcn, then bundles to a single HTML file with Parcel. Without it, the outputs were "minimal." — [Claude blog](https://claude.com/blog/improving-frontend-design-through-skills)

### Inferences
- There are two archetypes. (a) **Template/kit-first**: Canva Magic Design, Adobe Text-to-Template, Gamma layouts, Figma Make kits, v0 on shadcn. This gives reliable, on-brand quality with a predictable ceiling, and it runs into sameness when the kit is generic. (b) **From-scratch with aesthetic steering**: Anthropic. This gives more range but needs explicit anti-default rules and a review step. For an HTML-writing assistant, a hybrid seems best: a curated set of style cards (tokens plus layout recipes) that the model adapts, not fills in verbatim.
- Every vendor separates *structure/content* from *theme/tokens*. Gamma's theme swap and Adobe and Canva brand kits are explicit examples. That suggests generating content and layout against CSS variables, so the style can be swapped without regenerating.
- Brand extraction from uploaded material (Adobe Extract Brand) is a feature worth copying: read colours, fonts and logos from a user's existing deck or image and turn them into a token card.

### Gaps
- No public technical documentation was found for how the Canva Design Model or Firefly Design Model plan layouts: whether they generate a layout tree, retrieve templates and edit them, or something else. All available descriptions are marketing.
- **Microsoft Designer, Kittl and Lovable were not researched in depth** (search budget). No documented architecture is cited here for them.
- v0's real current system prompt is not officially published. The colour and font caps above come from leaked mirrors.
- How Gamma's generator chooses among its fixed layouts is not documented.

## 2. Research on LLM layout and graphic-design generation and on visual self-refinement

### Takeaway
Research supports three levers. (1) **Structured intermediate representations**: a JSON design plan, CSS-like layout, or section-wise specs before rendering. (2) **Retrieved in-context exemplars**. (3) **A render → VLM critic → revise loop**, which reliably adds about 10% on judged quality, with most of the gain from the critic and diminishing returns after 1–3 rounds. Text legibility (contrast, thin fonts, cramped areas) is the most common failure that research systems report.

### Cited Findings
**Layout and design generation**
- **LayoutGPT** (NeurIPS 2023) serialises layouts as CSS (`left`, `top`, `width`, `height`) because "image layouts are highly similar to how CSS formats the layout of a webpage." It beats text-to-image models by 20–40% on layout and matches a supervised state-of-the-art method, using in-context exemplars (16 for numerical tasks, 8 for spatial). — [arXiv 2305.15393](https://arxiv.org/abs/2305.15393v2); [NeurIPS supplement](https://papers.neurips.cc/paper_files/paper/2023/file/3a7f9e485845dac27423375c934cb4db-Supplemental-Conference.pdf)
- **LayoutPrompter** is training-free. It combines input-output serialisation, *dynamic exemplar selection* (retrieve similar examples) and *layout ranking* (generate several candidates and rank them), and competes with or beats trained methods. — [arXiv 2311.06495](https://arxiv.org/abs/2311.06495v1)
- **COLE** (Microsoft Research) is a hierarchical pipeline of fine-tuned LLM, multimodal and diffusion models. It goes from a vague intent to a multi-layer, editable design and introduced the DESIGNINTENTION benchmark. — [Microsoft Research: COLE](https://www.microsoft.com/en-us/research/?p=1017303)
- **OpenCOLE** (CyberAgent, 2024) reimplements COLE in stages:
  - a Design-LLM produces a JSON design plan (description, keywords, background and object captions with coordinates, headings), using GPT-3.5 with 5 in-context examples;
  - a fine-tuned SDXL produces a text-free background;
  - a LLaVA-based typography model outputs per-text JSON attributes (font, size, colour, letter spacing);
  - a renderer composites the layers, so the text stays editable and legible. — [arXiv 2406.08232](https://arxiv.org/html/2406.08232v1)
- OpenCOLE's evaluation has GPT-4V score 1–10 on five criteria: design and layout, content relevance, typography and colour, graphics and images, and innovation. OpenCOLE scored 6.3 and COLE 6.0, against 7.2 for SDXL and 7.9 for DALL-E 3. The image models' text is not editable. Reported failures:
  - low text legibility from long unbroken sentences, small empty areas, poor colour contrast and thin fonts;
  - a GPT-4V judge that rates images without text highly. — [arXiv 2406.08232](https://arxiv.org/html/2406.08232v1)
- **PosterLLaVA** (2024) is a multimodal LLM that generates layouts as JSON and includes a text-to-poster system that outputs editable SVG posters. It uses COLE and OpenCOLE as baselines. — [arXiv 2406.02884](https://arxiv.org/html/2406.02884v3)

**Webpage and HTML generation**
- **Design2Code** is a benchmark of 484 real web pages for converting screenshots to code. Models "mostly lag in recalling visual elements" and struggle with correct layout. It tested visual self-revision prompting, where the model sees the reference and its own render. — [arXiv 2403.03163](https://arxiv.org/abs/2403.03163)
- **Vision-Guided Iterative Refinement for Frontend Code Generation** (arXiv 2604.05839, 2026) runs this loop:
  1. A generator writes a single-file HTML/Tailwind page.
  2. Selenium takes a screenshot.
  3. A VLM visual critic (Claude Sonnet 4.5) critiques layout, styling, hierarchy and usability.
  4. A code critic merges that critique with the code.
  5. An improver rewrites the page.
  6. An evaluator keeps the best version. The loop runs 3 cycles.

  Results:
  - **Sonnet 4.5**: 7.58 → 8.40 for the best version (+10.8%). **Haiku 4.5**: 7.44 → 8.16 (+9.8%). **Qwen-14B**: 5.24 → 6.17 (+17.8%).
  - **Refinement without a critic: only +1.5%.**
  - Gains shrink with each cycle, while tokens grow from about 2.6k to about 46k.
  - Visual task accomplishment rose most (+26%). Code quality fell slightly (−2 to −3%).
  - About 43% of critiques were "visual polish" and about 26% were "missing elements."
  - A four-dimension VLM judge (visual task, aesthetics, code task, code quality) agreed with human preferences 69.5% of the time, against 48.5% for a single-score judge.
  - Distilling the best outputs into LoRA recovered about 25% of the gain at single-pass cost. — [arXiv 2604.05839](https://arxiv.org/html/2604.05839v1)
- **WebGen-V Bench** (arXiv 2510.15306) proposes section-wise structured representations (section metadata, local screenshots, JSON text and image assets) and section-level evaluation. According to search snippets, one round of refinement from structured section data beat refinement from a full-page screenshot plus the whole HTML. I could not verify that from the full text. — [arXiv 2510.15306](https://arxiv.org/abs/2510.15306)
- **ReLook** (arXiv 2510.11498) uses a multimodal LLM critic on rendered pages as the feedback signal for RL training of web-coding agents. **VisRefiner** (arXiv 2602.05998) trains models to compare their render against a target and fix the code, which improves both single-step quality and self-refinement. — [VisRefiner](https://arxiv.org/html/2602.05998); ReLook comes from search snippets only.

### Inferences
- For the skill, a useful pattern is: **plan as structured data (tokens, layout grid, text hierarchy) → write HTML → render → critique with an explicit rubric → fix → keep the best.** The critic matters far more than simply "try again" (+10% against +1.5%).
- One or two critique rounds capture most of the gain, and a third costs a lot of tokens for little return. Cap the loop at about 2 rounds and stop early when no high-severity problems remain.
- Critiquing **per section or region**, with DOM-measured facts, probably beats asking a VLM about a whole-page screenshot. That fits WebGen-V's direction and the VLM's tendency to miss accessibility and small text.
- OpenCOLE's main failures (legibility, contrast, thin fonts, cramped text areas) are exactly what DOM and CSS checks can catch deterministically. They should not be left to the vision critic.
- Generating several candidates and ranking them (LayoutPrompter, "keep the best" in CITL) is a cheap way to improve both quality and variety.

### Gaps
- No paper was found that measures these techniques for *print and social graphics written in HTML/CSS*, such as banners and posters. The evidence comes from web pages and from image or SVG posters.
- **Graphist** (Hierarchical Layout LMM) and **DesignProbe** turned up nothing in this round of searches. Their claims are not included.
- WebSight was not researched in this round.
- No numbers were found for Design2Code's self-revision gain. My recollection is that it was small, but that is unverified.

## 3. Failure modes of LLM-made designs and the counter-rules used in practice

### Takeaway
The failures are well documented. They come from the model drifting to the statistical average ("distributional convergence"): Inter, purple-on-white gradients, identical rounded cards, centred everything, little motion, and Western-centric aesthetics. In practice the counter-rules are explicit lists of banned defaults plus a positive push toward one bold, subject-grounded direction. Banning things alone moves the convergence to a new default (Space Grotesk). Diversity needs explicit sampling of directions, not just bans.

### Cited Findings
- The documented defaults are Inter, purple gradients on white, minimal animation, Roboto, Open Sans, Lato and system fonts. — [Claude blog](https://claude.com/blog/improving-frontend-design-through-skills)
- The current anti-slop list from the anthropics/skills `frontend-design` SKILL.md:
  - the SaaS card kit (identical rounded cards, one radius, the same soft shadow, gradient washes);
  - cream with terracotta; near-black with acid green or vermilion; tinted near-black used as black;
  - single-word accents in headlines; all-caps labels and labels nobody needs;
  - middle-dot metadata strings; "WORD — fragment" labels; trailing arrows; decorative numbering;
  - a big number plus gradient hero by default; fade-up on every section; hover effects on every card. — [SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)
- Counter-rule from the leaked v0 prompt: cap the palette at 5 colours, avoid prominent purple or violet unless asked, at most 2 font families, limited gradients. — [Mintlify mirror](https://www.mintlify.com/x1xhlol/system-prompts-and-models-of-ai-tools/commercial/v0) (unofficial)
- New defaults appear after bans: "Claude still converged on Space Grotesk." — [Claude blog](https://claude.com/blog/improving-frontend-design-through-skills)
- Homogenisation risk in "vibe-coded" web design is analysed in arXiv 2603.13036. The paper says LLMs default to a dominant, often Western-centric aesthetic and proposes "productive friction" as the remedy. It is a risk analysis, not a measurement. — [arXiv 2603.13036](https://arxiv.org/pdf/2603.13036)
- **Mine-Sample-Render (MSR)** (Triaridis, Sharp, Jojic, October 2026) moves diversity into an explicit sampling step:
  1. Mine interpretable categories from a corpus of real artefacts and compute their frequency statistics.
  2. Sample an attribute configuration from those statistics.
  3. Use the generative model only to *render* that configuration.

  The authors evaluated it on webpage design among other domains. They say LLM webpages "collapse to a very specific look and design structure" and that schema-conditioned generation increased visual and structural diversity over prompt-only generation. — [arXiv 2610.21185](https://arxiv.org/abs/2610.21185) (exact numbers not retrieved; the PDF was too large to fetch)
- Richer, individualised conditioning lowered sameness in another domain (AI fiction): within-group similarity was 0.580 with complex prompts against 0.682 with basic ones. — [arXiv 2606.02293](https://arxiv.org/pdf/2606.02293)
- OpenCOLE's legibility failures: long unbroken sentences, text in areas that are too small, poor contrast, thin fonts. — [arXiv 2406.08232](https://arxiv.org/html/2406.08232v1)
- **Vietnamese diacritics**:
  - In a Discourse bug report, stacked diacritics (e.g. "Ằ") were clipped at `line-height: 1.1`, and about 1.6 fixed it. The thread says `overflow: visible` is a workaround and the real fix is enough line-height. — [Discourse meta](https://meta.discourse.org/t/in-title-bar-n-and-similar-diacriticals-are-clipped-in-linux/67303?page=2)
  - Type designers disagree on whether to shrink the stacked marks. One view: Vietnamese accented capitals should not be shrunk. Clipping also depends on the font's Win and Typo ascent metrics. — [TypeDrawers](https://typedrawers.com/discussion/comment/32661); [High-Logic: font metrics](https://www.high-logic.com/en/font-editor/fontcreator/tutorials/font-metrics-vertical-line-spacing)
  - Google Fonts' own guide covers diacritic handling. — [Google Fonts guide: diacritics](https://googlefonts.github.io/gf-guide/diacritics.html)
  - Not all fonts stack Vietnamese marks well. Public Sans stacked them "legibly, though not in the preferred manner." — [Public Sans issue #85](https://github.com/uswds/public-sans/issues/85)
  - Vietnamese-specific design issues are collected at [vietnamesetypography.com/design-challenges](https://www.vietnamesetypography.com/design-challenges/)

### Inferences
Counter-rules for the skill:
- **Ban list** with reasons: the Inter/Roboto default, purple-blue gradient on white, the identical-card kit, everything centred, fade-up everywhere, near-black #111.
- **Positive rule**: pick one direction grounded in the subject (industry, materials, local vernacular) and spend the boldness in one place.
- **Diversity through sampling, not bans**: keep a catalogue of style cards. Before generating, sample or rotate a card (and a layout archetype) weighted away from recently used ones, MSR-style, and don't let the model choose "freely." Record which card each output used so repeats are visible.
- **Vietnamese-specific rules**:
  - Choose only Google Fonts with full Vietnamese subsets and well-designed stacked marks (`subset=vietnamese`).
  - Set display-type `line-height` no tighter than about 1.15–1.25. For tight headlines, add `padding-block` on the text box instead of `overflow: hidden`.
  - Test with a string such as "ẰẴẶ Ỗ Ữ Ỹ — Quyết định".
  - Never use `overflow: hidden` on a single-line headline box.

  The 1.15–1.25 range for display headlines is an inference. The only measured clipping point found was 1.1, from one forum report.

### Gaps
- No quantitative study was found that measures how often LLM designs are "all centred" or "low contrast." Those are practitioner observations, not measurements.
- No source specific to Vietnamese and AI-generated design was found.

## 4. Rubrics and tooling for automatically evaluating design quality

### Takeaway
Published automatic evaluation uses VLM-as-judge with **multi-dimensional rubrics**, which agree with humans clearly more often than a single overall score (69.5% against 48.5%). VLM judges have known biases, such as missing accessibility problems and over-rating image-only designs. So the rubric should be paired with deterministic DOM and CSS measurements.

### Cited Findings
- OpenCOLE/COLE GPT-4V rubric, scored 1–10 per criterion: design and layout; content relevance; typography and colour; graphics and images; innovation. — [arXiv 2406.08232](https://arxiv.org/html/2406.08232v1)
- The CITL judge uses four dimensions, 1–10 each: visual task accomplishment, aesthetic quality, code task accomplishment, code quality. It agrees with humans 69.5% of the time against 48.5% for a single score, with 8.5% draws against 28.5%. The critic prompt covers layout, colour and contrast, button styling, hierarchy and usability. Stated limitation: the VLM judge "may miss accessibility issues." — [arXiv 2604.05839](https://arxiv.org/html/2604.05839v1)
- WebGen-V evaluates text, layout and visuals together, section by section. — [arXiv 2510.15306](https://arxiv.org/abs/2510.15306)
- Anthropic's skill requires accessible contrast, visible focus states, reduced-motion support and screenshot review "if possible," and warns about CSS specificity conflicts that break spacing. — [SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)

### Inferences
These are recommendations, not taken from any single source.
- Use a **two-layer evaluator**.
  - **Layer A, deterministic checks** run in the webview with `getBoundingClientRect` and `getComputedStyle`:
    1. Text overflow: `scrollWidth > clientWidth` or `scrollHeight > clientHeight` on text nodes, and elements extending past the canvas or safe area.
    2. Overlapping text boxes.
    3. WCAG contrast of each text node against its effective background. Gradients and images need sampling from the rendered pixels.
    4. Minimum font size relative to the canvas (for example, body text at least 1/40 of the short edge on social graphics).
    5. Number of font families (at most 2) and number of distinct colours.
    6. Diacritic clipping: the line box is shorter than the glyph ink, or `overflow: hidden` sits on a headline.
    7. Fonts actually loaded (`document.fonts.check`).
    8. Alignment: count distinct left edges as a measure of grid coherence.
    9. Whitespace ratio and margin consistency.

    axe-core can supply the accessibility and contrast checks for HTML.
  - **Layer B, VLM rubric** on a screenshot, scored per dimension with a short reason for each:
    - hierarchy (one clear focal point, then a second and third level);
    - alignment and grid;
    - contrast and legibility at the intended viewing distance;
    - whitespace and balance;
    - typography quality (pairing, scale contrast, rag and line breaks);
    - brand or theme coherence;
    - fit to the brief (all required content present);
    - distinctiveness (a check for the ban list).
- Feed Layer A's results *into* the VLM critique prompt. That grounds the critic and covers the VLM's accessibility blind spot.
- Score each dimension separately and fix by severity; don't optimise a single total.

### Gaps
- No public, validated rubric for *graphic design* (posters and banners, not web pages) was found with measured agreement with humans, apart from the COLE/OpenCOLE GPT-4V criteria, which the authors themselves flag as biased.
- Tools for checking contrast over images or gradients were not researched. Pixel sampling is the inferred approach.

## 5. Recommended structure for a design skill

### Takeaway
The documented systems and the research point to the same structure: **style cards (tokens) + recipes per format + an explicit ban list + a mandatory plan-before-build step + a render → measure → critique → fix loop of 1–2 rounds**. Diversity comes from sampling the style card and layout archetype, not from asking the model to be creative.

### Cited Findings
- A short, "right-altitude" aesthetic prompt is loaded only for design tasks, with sections per dimension and an anti-convergence reminder. — [Claude blog](https://claude.com/blog/improving-frontend-design-through-skills)
- Draft a compact token system first (4–6 named colours, type roles, a layout concept as an ASCII wireframe, principles), review it for generic defaults, then build. — [SKILL.md](https://raw.githubusercontent.com/anthropics/skills/main/skills/frontend-design/SKILL.md)
- Figma Make says written guidelines alongside the kit are "critical" for reliable output. — [Figma dev docs](https://developers.figma.com/docs/code/bring-your-design-system-package)
- Theme and token separation lets one swap restyle a whole deck (Gamma). Brand kits constrain colours and fonts (Adobe). — [Gamma guide](https://gamma.app/explore/content/guides/gamma-ai-presentation-tool-flexible-layout-customization-guide); [Adobe](https://business.adobe.com/products/express-business/scale-on-brand-content.html)
- Retrieved in-context exemplars and ranking several candidates improve layout without training. — [LayoutPrompter](https://arxiv.org/abs/2311.06495v1); [LayoutGPT](https://arxiv.org/abs/2305.15393v2)
- A critic loop adds about 10%. Most of the gain comes from the critic, and returns diminish over 3 cycles. — [arXiv 2604.05839](https://arxiv.org/html/2604.05839v1)
- Sampling attributes from mined statistics before rendering increases diversity in webpage design. — [arXiv 2610.21185](https://arxiv.org/abs/2610.21185)

### Inferences
Proposed skill layout:
1. **SKILL.md (short, roughly 400–800 tokens)**
   - The convergence problem, the workflow, and the ban list.
   - Rules for when to load the references.
2. **`styles/` catalogue of style cards**, 15–30 cards. Each card has:
   - name and mood keywords;
   - **tokens**: 4–6 named colours with roles, display and body fonts (Google Fonts with confirmed Vietnamese support), type scale ratio, radius, stroke and shadow, texture or background recipe;
   - suitable and unsuitable subjects;
   - 1–2 small reference HTML snippets;
   - "signature move": the one place to spend boldness.

   Include local and cultural cards (for example Vietnamese propaganda-poster style, Tết, Đông Hồ woodcut, Saigon neon signage) to counter Western-centric defaults.
3. **`formats/` recipes per format**: banner, horizontal banner, poster A-size, social 1:1 and 4:5, story 9:16, landing page. Each recipe gives:
   - canvas size and safe zones;
   - 3–5 *layout archetypes* as ASCII wireframes (asymmetric split, full-bleed type, modular grid, diagonal, centred-only-when-justified);
   - text-length budgets per slot;
   - minimum font sizes.
4. **Generation steps**
   1. Pick or sample a style card and layout archetype, avoiding recent ones. Respect a brand kit if the user has one, extracting it from uploaded material where possible.
   2. Write a plan as JSON or tokens.
   3. Write HTML using CSS variables for every token.
   4. Render.
   5. Run deterministic checks.
   6. Run the VLM rubric critique with the check results attached.
   7. Fix.
   8. Do at most 2 rounds and keep the best.

   For important outputs, optionally generate 2–3 variants with different cards and let the user choose. That mirrors Canva and Adobe offering several templates.
5. **Checklist (mandatory before finishing)**:
   - no overflow or clipping, including Vietnamese diacritics;
   - contrast of at least 4.5:1 for body text and 3:1 for large text;
   - at most 2 font families and at most 5 colours;
   - one clear focal point;
   - consistent margins and alignment to a grid;
   - nothing from the ban list;
   - all required content present;
   - fonts loaded.

### Gaps
- No A/B evidence was found comparing "style-card catalogue" against "aesthetic rules only" for LLM HTML graphics. The recommendation is synthesised from the sources above, not measured.
- The right number of style cards and how to weight the sampling for best diversity without losing quality are not established. MSR suggests mining the statistics from a real corpus, such as a set of good Vietnamese posters and banners.
