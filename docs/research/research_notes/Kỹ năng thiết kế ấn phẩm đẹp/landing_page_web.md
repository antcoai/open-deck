# Landing page / one-page website design 2025–2026: trends, conversion craft, modern responsive CSS

Notes as of 2026-12-18. About 17 tool calls. Most trend sources are agency or vendor blogs, so treat them as industry opinion. Conversion data comes mainly from Unbounce's benchmark (41K pages) and CXL's eye-tracking study. Browser support is taken from web.dev and caniuse posts from 2026.

## 1. Current landing page trends: what they look like and which fit small businesses, education and events

### Takeaway
In 2026 the trends that matter are clarity-first pages and a strong brand "signature", not decoration. Several are safe on conversion pages:
- bento grids (built correctly for mobile)
- dark mode with contrast checked in both themes
- oversized or editorial type
- a full brand palette
- short copy
- scroll cues that run in CSS

Brutalism and maximalism, heavy 3D or video heroes, and JS scroll-jacking are risky for small business, education and event pages. "Handmade" and art touches are a growing counter-trend to generic AI-looking output.

### Cited Findings
**Webflow's 8 trends for 2026:**
- **Proprietary effects:** custom filters, signature animations and brand-specific effects ("Custom filters, signature animations, brand-specific effects that can scale across touchpoints") — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **Art converging with advanced UI:** vintage illustration, classical art and hand-drawn elements next to product UI, "presenting product interfaces as if they were gallery pieces". Examples: Pencil.dev's ASCII-art classical figure; Rootly's product UI over an impressionist landscape. — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **Minimalism in copy:** short messages, "Letting white space and design carry more of the communication load" (Ruul, Sandbar). — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **"TL;DR experience":** an overview or pitch-deck-style summary up front, with depth available on demand (Flabbergast). — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **"Explosion of color":** a whole palette across backgrounds, icons and loaders instead of one accent (Tesoro, Hurry Up and Have Fun). — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **Dynamic text treatments:** key words shift or are emphasized as you read, and text appears as if being written. — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **Guided scrolling:** progress indicators and numbered steps that advance on scroll. — [Webflow](https://webflow.com/blog/web-design-trends-2026)
- **"Infinite canvas":** dot grids, node lines, wide open space. — [Webflow](https://webflow.com/blog/web-design-trends-2026)

**Netguru's adopt / test / skip verdicts:**
- **Bento grids: ADOPT, with a warning.** "Tiles spanning 2x1 or 2x2 columns on desktop fall into one long column on a phone." Write the DOM in priority order, because screen readers follow DOM order. Keep body weight at 400 or more. — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Dark mode: "table stakes in 2026".** Every color pair must pass contrast in both themes. Earthy palettes (clay, olive, sand) sit at mid luminance: "terracotta text on a sand background often fails." — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Scroll animations / scrollytelling / parallax: TEST, CSS-first.** They are worth it "when they run in CSS on the compositor". JS scroll listeners raise INP risk. No scroll-jacking in production. Don't lazy-load the hero image. — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Brutalism, maximalism, retro: SKIP on conversion pages.** "Pure yellow on white measures well under 2:1" against the 4.5:1 needed for body text. Use these styles for portfolios or campaigns only. — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Kinetic or variable-font type: TEST, hero only.** Animating a font axis can re-wrap text and cause CLS, so reserve the space. WCAG 2.2 SC 2.2.2 requires a pause control for auto-starting motion longer than 5 s. — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Unedited AI output:** it "converges on similar layouts and stock-looking imagery". — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **3D and video heroes: TEST**, only when the product is spatial. The median mobile page weighs 2,559 KB (HTTP Archive Web Almanac 2025). — [Netguru](https://www.netguru.com/blog/top-web-design-trends)

**Other trend lists:**
- Other 2026 lists name bento grids, oversized or "hero" typography, variable fonts, anti-AI hand-drawn imperfection, and "Human Scribble" for personality-driven brands. — [DesignRush](https://www.designrush.com/trends/web-design-trends); [Line25](https://line25.com/articles/web-design-trends-2026/); [Naturaily](https://naturaily.com/blog/web-design-trends); [Bubble](https://bubble.io/blog/web-design-trends/)
- Landing-page-specific lists:
  - lighter visuals instead of autoplay video and heavy animation, and contrast and legible type over bold color — [Zoho](https://www.zoho.com/landingpage/landing-page-design-trends.html)
  - light and dark versions of the same page — [Involve.me](https://statamic.involve.me/blog/landing-page-design-trends)
  - CTAs placed "where a decision naturally occurs", and pages that deliver value even if the visitor never scrolls — [Graphic Design Junction](https://graphicdesignjunction.com/2026/01/landing-page-design-trends-2026/)

### Inferences
- **Small businesses (shops, cafés, spas, local services):** use a clean light theme with one strong brand palette, real photos (not stock), a bento "why us" grid, and hand-made touches (a scribble underline, a handwritten note font for one accent word).
- **Education (centres, courses):** use an editorial layout (big serif headline, generous white space), a stats band, and guided numbered steps for the enrolment process.
- **Events:** use oversized display type for the date and title, a dark theme or a full colour explosion, a countdown-free static date block, and a schedule shown as a timeline.
- **Glassmorphism:** none of the sources fetched gave it a verdict. If used, keep it to small surfaces such as a sticky header or a badge, behind `backdrop-filter`, and test contrast over the busiest part of the background.
- **Gradient meshes:** no strong 2026 evidence was found either way. They fit "explosion of color" as a background, not behind body text.

### Gaps
- I did not visit the Awwwards, Land-book, Lapa Ninja or One Page Love galleries directly, so there is no first-hand analysis of what their 2025–2026 winners share. The common patterns above come from trend articles instead.
- I found no dedicated source on glassmorphism's 2025–2026 revival, or on an "AI-aesthetic backlash" beyond passing mentions.

## 2. Section-by-section patterns that convert, with evidence

### Takeaway
Plain, short copy converts best: 5th–7th grade reading level, roughly 250–750 words for service or SaaS pages. Use a static hero (not a carousel) with one clear CTA. Use photo testimonials and recognizable logos as proof, especially near decision points. Put FAQs in accordions on mobile, with the most common questions first. Give large tap targets to the primary CTA.

### Cited Findings
**Copy length and reading level (Unbounce):**
- Pages written at a 5th–7th grade reading level convert nearly twice as well as pages written at a professional level. — [Unbounce via PR Newswire](https://prnewswire.com/news-releases/unbounces-2024-conversion-benchmark-report-proves-that-attention-spans-are-declining-and-so-are-conversion-rates-302239407.html); [Unbounce report](https://unbounce.com/conversion-benchmark-report/?trk=s-bl)
- **Professional services:** the median conversion rate is 12.9% at grade 5–7 and 6.6% at grade 8–9, a 49% drop. The ideal length is 275–745 words. — [Unbounce professional services](https://unbounce.com/conversion-benchmark-report/professional-services-conversion-rate/)
- **SaaS:** ideal length is 250–725 words. **Ecommerce:** under 300 words, at grade 8 or easier. — [Unbounce SaaS](https://unbounce.com/conversion-benchmark-report/saas-conversion-rate/); [Unbounce](https://unbounce.com/conversion-benchmark-report/?trk=s-bl)
- **Business services:** reading ease and word count show no link to conversion. — [Unbounce](https://unbounce.com/industry/business-services/)
- **Scope of the 2024 data:** 41K+ landing pages, 464M visitors and 57M conversions, July 2023 – July 2024. Word count covers every meaningful text on the page: headings, CTAs, testimonials and fine print. — [Unbounce methodology](https://unbounce.com/conversion-benchmark-report/methodology/)

**Hero:**
- **Carousels:** Baymard found that 46% of ecommerce homepage carousels have UX issues. Slides trigger banner blindness because they resemble ads. — [Baymard](https://baymard.com/blog/homepage-carousel)
- Rotating-banner slides rarely get more than 1% of homepage visits clicking them. — [Winnipeg design system](https://legacy.winnipeg.ca/designsystem/patterns/hero-banners)
- NN/g suggests that "a static hero or integrating content in the UI may be better solutions" than a carousel. — [NN/g](https://www.nngroup.com/articles/designing-effective-carousels/)

**Social proof (CXL eye-tracking study, web-hosting landing page):**
- Testimonials with photos gave significantly better recall (p = 0.0035).
- High-profile client logos beat low-profile logos for recall.
- Proof formats did not differ in time to first fixation, which averaged about 8.3 s.
- — [CXL](https://cxl.com/research-study/social-proof/)
- Proof matters most "where people decide, like pricing and checkout". This is guidance, not measured. — [CXL](https://cxl.com/good-testimonials-examples/)
- **Counterpoint:** Chris Goward (WiderFunnel) found that social proof sometimes lost in tests, and called testimonials "often overrated". — [CXL](https://cxl.com/research-study/social-proof/)
- The US FTC rule banning fake reviews and testimonials took effect in October 2024. — [CXL](https://cxl.com/good-testimonials-examples/)

**FAQ:**
- NN/g: on mobile, accordions are "one of the most useful design elements" for long content. They can disorient users, and their use on desktop "is not always recommended". — [NN/g mobile accordions](https://www.nngroup.com/articles/mobile-accordions/); [NN/g desktop](https://www.nngroup.com/articles/accordions-on-desktop/)
- Put the most common questions first. Never hide critical information inside an accordion. — [Shopify](https://www.shopify.com/id/blog/accordion-ui-design); [Visa design system](https://design.visa.com/components/accordion/usage/)

**CTA and tap targets:**
- NN/g gives a minimum tap target of about 1 cm × 1 cm. Primary CTAs "deserve a larger tap target". — [NN/g](https://www.nngroup.com/articles/touch-target-size/)
- For sticky top or bottom bars, aim for targets of about 44–46 px or more (Steven Hoober's research, via Smashing). — [Smashing Magazine](https://www.smashingmagazine.com/2023/04/accessible-tap-target-sizes-rage-taps-clicks)

### Inferences
**Recommended section order:**
1. Hero: an outcome headline of ≤ 10 words, one subline, one primary CTA and one optional secondary text link
2. A logo or trust strip right under the hero
3. Problem → benefits (bento)
4. How it works (3 numbered steps)
5. Stats and photo testimonials
6. Pricing, with proof next to it
7. FAQ as `<details>`, most common question first
8. Final CTA band
9. Footer with address, map, hours and contact

**Headline formula:** "[Outcome the customer wants] + [for whom / without what pain]". Keep the CTA label as a verb plus the result, e.g. "Đặt lịch miễn phí" (book for free) or "Nhận báo giá" (get a quote).

**Copy budget:** an AI building these pages should hold total copy to about 300–700 words and write short Vietnamese sentences. A Vietnamese reading-grade metric is not established, so "grade 5–7" is a proxy.

### Gaps
- I did not fetch NN/g or Baymard research on pricing-table layout, on sticky mobile CTA bars specifically, or on headline formulas. No NN/g study on sticky CTAs was found.
- I did not find an Unbounce figure for education or events specifically in this pass.

## 3. Mobile-first rules and Vietnamese user behaviour

### Takeaway
Use tap targets of 44 px (≈1 cm) or more, with larger ones for the primary CTA and sticky bars. Keep pages light: the median mobile page is already about 2.5 MB. Never lazy-load the hero image, and put maps behind a facade or `loading="lazy"`. In Vietnam, Zalo (about 79M MAU) and chat are the expected contact channels, so a contact bar with phone, Zalo and Messenger is standard practice. There is no measured conversion data for it.

### Cited Findings
- **Tap targets:** 1 cm minimum (NN/g); 44 × 44 px (Apple, Salesforce); 44–46 px or more for sticky bars. — [NN/g](https://www.nngroup.com/articles/touch-target-size/); [Salesforce](https://developer.salesforce.com/docs/atlas.en-us.198.0.salesforce1.meta/salesforce1/tap_target_size.htm); [Smashing](https://www.smashingmagazine.com/2023/04/accessible-tap-target-sizes-rage-taps-clicks)
- **Page weight:** the median mobile page is 2,559 KB. Hero parallax must not lazy-load the hero (LCP) image. — [Netguru](https://www.netguru.com/blog/top-web-design-trends)
- **Google Maps embeds:**
  - Add `loading` to the iframe from the Maps Embed API. Native lazy-loading can be inconsistent because it depends on distance from the viewport and connection type. — [web.dev](https://web.dev/articles/embed-best-practices)
  - A facade (a static image or link that swaps in the real embed on click) gives the best performance. Lighthouse flags third-party embeds that could use a facade. — [web.dev](https://web.dev/articles/embed-best-practices); [Chrome Lighthouse](https://developer.chrome.com/docs/lighthouse/performance/third-party-facades?hl=th); [corewebvitals.io](https://www.corewebvitals.io/pagespeed/google-maps-100-percent-pagespeed)
- **Zalo's scale (self-reported):** about 79M monthly active users and about 2B messages a day (September 2025). — [Zalo](https://zalo.me/en/product/zalo)
- **Q&Me (March 2025):** Zalo leads Vietnam's messaging apps. — [8x8](https://cpaas.8x8.com/en/blog/unlock-vietnamese-markets-with-zalo-for-business/)
- **Chat habits:** 89% of Vietnamese online consumers message a business at least once a week (VietnamNet, early 2026, as cited). — [Advertising Vietnam](https://advertisingvietnam.com/article/chat-first-customer-experience-la-gi-vi-sao-chat-dang-tro-thanh-giao-dien-moi-cua-cx)
- **Floating contact buttons:** WordPress plugins that bundle hotline, Zalo, Facebook, Messenger and email into one floating button are common in Vietnam. Their conversion claims are marketing only. — [WP plugin](https://mg.wordpress.org/plugins/all-in-one-contact-buttons-wpshare247/)

### Inferences
**Mobile contact bar:**
- Use a fixed bottom bar of about 56–64 px with 2–3 equal buttons:
  - `tel:` — "Gọi ngay" (call now)
  - Zalo — `https://zalo.me/<số điện thoại>` (phone number)
  - Messenger — `https://m.me/<page>`
- Add `padding-bottom: env(safe-area-inset-bottom)`.
- Add `padding-bottom` to `body` so the footer isn't covered.
- Hide the bar on desktop and show inline buttons there instead.
- The link formats come from common practice, not from a fetched source.

**Mobile typography:**
- Body text of 16 px or more, line-height about 1.5–1.7 (Vietnamese diacritics need extra line-height), and line length around 45–75 characters (`max-width: 65ch`).
- These are widely held standards, but I did not fetch a source for them in this pass.

**Address block:**
- Show the address as text, plus a "Chỉ đường" (directions) link to `https://maps.google.com/?q=...`.
- Use a lazy iframe or a static facade, not an eager map.

### Gaps
- I found no measured A/B data on Zalo or Messenger buttons or on sticky call bars in Vietnam.
- I did not fetch an NN/g source on line length or mobile font size.

## 4. Modern CSS for this without JS, and browser support as of December 2026

### Takeaway
Everything needed for a one-page site now works in all major engines without JS:
- fluid `clamp()` type
- `grid` with `auto-fit` and `minmax`
- container queries
- `:has()`
- `oklch()` and `color-mix()`
- same-document view transitions
- scroll-driven animations (Baseline since Firefox 159, October 2026)

Cross-document view transitions are still partial in Firefox, so use them only as progressive enhancement. Always gate motion behind `prefers-reduced-motion`.

### Cited Findings
- **Scroll-driven animations:** now **Baseline newly available**. "With support in Chrome, Safari, and now Firefox 159, scroll-driven animations are Baseline Newly available." Chrome has supported them since 115 and Safari since 26. — [web.dev Oct 2026](https://web.dev/blog/web-platform-10-2026); [InfoQ](https://infoq.com/news/2026/12/firefox-159-scroll-animations); [Mozilla intent to ship](https://groups.google.com/a/mozilla.org/g/dev-platform/c/uLZPrpA5Ic0)
  - Older pages (for example Netguru, and an early-2026 guide) still say Firefox support is unstable. They predate Firefox 159.
  - Users on older Firefox still need a fallback: the content must be visible without the animation.
- **Same October 2026 post:** CSS typed arithmetic became Baseline (Firefox 158). Chrome 156 added `random()`, which is Chrome-only. — [web.dev](https://web.dev/blog/web-platform-10-2026)
- **Same-document view transitions:** Baseline newly available since October 2025. — [web.dev](https://web.dev/blog/same-document-view-transitions-are-now-baseline-newly-available.md.txt)
- **Cross-document view transitions:**
  - an Interop 2026 focus area, including `rel="expect"` and `blocking="render"` — [Mozilla Hacks](https://hacks.mozilla.org/2026/02/launching-interop-2026/); [web.dev Interop 2026](https://web.dev/blog/interop-2026)
  - caniuse lists Firefox 144–161 as *partial* — [caniuse](https://caniuse.com/cross-document-view-)
- **Anchor positioning:** Safari and Firefox shipped it in 2025, and Interop 2026 continues the work on consistency. — [WebKit](https://webkit.org/?p=17818)
- **Baseline 2026 list:** includes container *style* queries and `@scope`. — [web.dev Baseline 2026](https://web.dev/baseline/2026.md.txt)
- **Container queries, `:has()`, `oklch()` and `color-mix()`:** all newly available in 2023 and widely available by 2025–2026. Exact dates conflict across sources:
  - Container queries: August 2025 vs June 2026.
  - `:has()`: widely available June 2026.
  - `color-mix()` and `oklch()`: October or November 2025.
  - — [web.dev Aug 2025 digest](https://web.dev/blog/baseline-digest-aug-2025.md.txt); [web.dev May 2026 digest](https://web.dev/blog/baseline-digest-may-2026.md.txt); [Flavio Copes](https://flaviocopes.com/modern-css-features/); [web.dev Baseline 2023](https://web.dev/blog/baseline2023?hl=en)
- **Fluid type (Utopia method):** define a type scale at a small viewport (about 320 px, ratio 1.2) and one at a large viewport (about 1500 px, ratio 1.333), then interpolate between them. Each heading keeps a fixed step in the scale. The Utopia calculator generates `clamp()` values. — [Utopia](https://utopia.fyi/blog/designing-with-fluid-type-scales/)

### Inferences
These are recipes built from the support facts above. The syntax is standard CSS but was not fetched in this pass.

**Fluid type:**
```css
--step-0: clamp(1rem, 0.95rem + 0.25vw, 1.125rem);
--step-5: clamp(2.07rem, 1.5rem + 2.8vw, 4.2rem);
```
Always mix `rem` with `vw` so browser zoom still works.

**Grid:**
```css
grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
```
- This gives feature and testimonial cards with no media queries.
- For a bento grid, use `grid-template-areas` or `span 2` inside `@media (min-width: 48rem)`, with the DOM in priority order.

**Container queries:** put `container-type: inline-size` on card wrappers, and use `@container (min-width: 30rem)` to switch a card between vertical and horizontal.

**`:has()` patterns:**
- `.card:has(img)` for cards that contain an image.
- `header:has(+ .hero)` for a header placed directly before the hero.
- `form:has(:invalid)` for forms with invalid fields.

**Colour:**
- Build the palette from one brand hue in `oklch(L C H)`.
- Derive tints with `color-mix(in oklch, var(--brand) 20%, white)`.
- Pair this with `color-scheme: light dark` and `light-dark()` for dark mode, and check 4.5:1 contrast in both themes.

**Scroll reveal:**
```css
@media (prefers-reduced-motion: no-preference) {
  @supports (animation-timeline: view()) {
    .reveal {
      animation: fade-up linear both;
      animation-timeline: view();
      animation-range: entry 0% cover 30%;
    }
  }
}
```
- Add a reading progress bar with `animation-timeline: scroll()`.
- Content must stay fully visible when the animation is unsupported.

**Small behaviours without JS:**
- FAQ: `<details name="faq">` gives exclusive accordions.
- Smooth in-page navigation: `scroll-behavior: smooth`, wrapped in a reduced-motion query.
- Offset for a sticky header: `scroll-margin-top`.

**Headings:** use `text-wrap: balance` on headings and `text-wrap: pretty` on paragraphs.

### Gaps
- I did not verify the exact Baseline status of `text-wrap: balance`/`pretty`, `light-dark()`, `<details name>`, `@starting-style` or `interpolate-size` in this pass.
- Container query and `color-mix()` dates conflict between sources, as noted above.

## 5. Showcases to learn from, and Google Fonts with Vietnamese support

### Takeaway
I did not fetch the galleries (Land-book, Lapa Ninja, Awwwards, One Page Love) directly. The trend articles suggest the 2025–2026 exemplars share these traits:
- a distinct brand signature (custom effect, illustration or palette)
- very short copy
- big type
- one clear CTA
- an overview-first structure
- motion used to guide, not decorate

### Cited Findings
- **Named exemplars:** Springboards, Anthropic, Pencil.dev, Rootly, Ruul, Sandbar, Flabbergast, Tesoro, Hurry Up and Have Fun, Habito Studio, Purpose Talent, Dropbox Dash × McLaren F1, Emons (Blue World Studio) and Flim. — [Webflow](https://webflow.com/blog/web-design-trends-2026)

### Inferences
**Font pairings with Vietnamese subsets, worth checking:**
- Be Vietnam Pro, a Vietnamese-designed sans and a good default
- Inter
- Montserrat
- Lexend (readability, good for education)
- Nunito
- Playfair Display or Lora (editorial serif)
- Noto Serif (already bundled in OpenDeck)
- Patrick Hand or Dancing Script (handmade accents)
- Bricolage Grotesque

Confirm the Vietnamese subset of each on fonts.google.com before using it. This list comes from prior knowledge and was not verified in this session.

### Gaps
- I did not analyze any gallery pages first-hand.
- I did not check Google Fonts Vietnamese-subset availability against the live site.
