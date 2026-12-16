---
name: Sentinel
description: Compact neutral engineering workspace with teal accents and light and dark themes.
colors:
  light-accent: "#087d69"
  light-accent-strong: "#006654"
  light-accent-soft: "#e4f4ee"
  light-good: "#087653"
  light-bad: "#bb403f"
  light-bad-soft: "#fff0ed"
  light-amber: "#a56812"
  light-bg: "#f5f7f7"
  light-surface: "#fff"
  light-rail: "#f0f4f3"
  light-surface-hover: "#f5f8f7"
  light-ink: "#152b2b"
  light-muted: "#5e7374"
  light-subtle: "#617778"
  light-line: "#dfe7e5"
  light-input: "#fff"
  dark-accent: "#50d4b1"
  dark-accent-strong: "#72e4c4"
  dark-accent-soft: "#183a32"
  dark-good: "#6dd8ab"
  dark-bad: "#f38f85"
  dark-bad-soft: "#382627"
  dark-amber: "#e5b76d"
  dark-bg: "#101719"
  dark-surface: "#151f22"
  dark-rail: "#111c1e"
  dark-surface-hover: "#1b282b"
  dark-ink: "#e4eeeb"
  dark-muted: "#9eb1b2"
  dark-subtle: "#8a9ea0"
  dark-line: "#29383b"
  dark-input: "#121d20"
  dark-primary-ink: "#10241e"
typography:
  headline:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "29px"
    fontWeight: 600
    lineHeight: 1.3
    letterSpacing: "-0.035em"
  title:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "14px"
    fontWeight: 600
    letterSpacing: "-0.015em"
  body:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "12px"
    lineHeight: 1.6
  label:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "11px"
    fontWeight: 500
  control:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "11px"
    fontWeight: 550
    lineHeight: 1.2
  navigation:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.2
  numeric:
    fontFamily: "\"Inter Variable\", Inter, sans-serif"
    fontSize: "22px"
    fontWeight: 550
    letterSpacing: "-0.025em"
  code:
    fontFamily: "ui-monospace, SFMono-Regular, Consolas, monospace"
    fontSize: "12px"
rounded:
  compact: "4px"
  small: "5px"
  control: "6px"
  notice: "7px"
  panel: "9px"
spacing:
  compact: "8px"
  control-block: "10px"
  small: "12px"
  control-inline: "14px"
  narrow-inset: "18px"
  section-gap: "20px"
  panel-inset: "22px"
  medium-inset: "25px"
  workspace-inset: "36px"
components:
  button-primary-light:
    backgroundColor: "{colors.light-accent}"
    textColor: "{colors.light-surface}"
    typography: "{typography.control}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
  button-primary-light-hover:
    backgroundColor: "{colors.light-accent-strong}"
  button-secondary-light:
    backgroundColor: "{colors.light-surface}"
    textColor: "{colors.light-ink}"
    typography: "{typography.control}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
  button-secondary-light-hover:
    backgroundColor: "{colors.light-surface-hover}"
  input-light:
    backgroundColor: "{colors.light-input}"
    textColor: "{colors.light-ink}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    padding: "10px 12px"
  navigation-selected-light:
    backgroundColor: "{colors.light-accent-soft}"
    textColor: "{colors.light-accent}"
    typography: "{typography.navigation}"
    rounded: "{rounded.control}"
    padding: "12px 13px"
  panel-light:
    backgroundColor: "{colors.light-surface}"
    rounded: "{rounded.panel}"
  button-primary-dark:
    backgroundColor: "{colors.dark-accent}"
    textColor: "{colors.dark-primary-ink}"
    typography: "{typography.control}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
  button-primary-dark-hover:
    backgroundColor: "{colors.dark-accent-strong}"
  button-secondary-dark:
    backgroundColor: "{colors.dark-surface}"
    textColor: "{colors.dark-ink}"
    typography: "{typography.control}"
    rounded: "{rounded.control}"
    padding: "10px 14px"
  button-secondary-dark-hover:
    backgroundColor: "{colors.dark-surface-hover}"
  input-dark:
    backgroundColor: "{colors.dark-input}"
    textColor: "{colors.dark-ink}"
    typography: "{typography.label}"
    rounded: "{rounded.control}"
    padding: "10px 12px"
  navigation-selected-dark:
    backgroundColor: "{colors.dark-accent-soft}"
    textColor: "{colors.dark-accent}"
    typography: "{typography.navigation}"
    rounded: "{rounded.control}"
    padding: "12px 13px"
  panel-dark:
    backgroundColor: "{colors.dark-surface}"
    rounded: "{rounded.panel}"
---

# Design System: Sentinel

## Overview

**Creative North Star: "Sentinel engineering workspace"**

The user-approved world is a compact engineering workspace: neutral surfaces,
teal accents, precise labels and an emphasis on evidence. Density supports scanning
run results and finding failed criteria. Inter supplies one consistent interface
voice; monospace is reserved for code and identifiers.

Light and dark themes share the same structure, dimensions and state vocabulary.
Flat panels, thin boundaries and restrained changes of surface tone establish the
hierarchy. Charts express available measurements; recorded examples and heuristic
scores stay explicitly identified.

**Verification scope:** This specification was extracted from
`apps/desktop/src/styles.css`, `App.tsx` and the React components in
`apps/desktop/src/components/` after the source fixes. The finish reviewer scored
all eight listed source fixes resolved, but its disposition remains **recapture**.
The CUA browser host was unavailable and there are no valid screenshots for this
pass. Rendered appearance, font loading, contrast in context, responsive overflow,
focus visibility and expanded evidence layouts remain visually unverified.

**Key Characteristics:**

- Compact typography and aligned numeric values.
- Neutral light and dark surfaces with teal actions and selection.
- Text labels and evidence alongside state colors.
- Flat panels and native controls with visible keyboard focus.

## Colors

Teal establishes action and selection; neutral tones carry most of the workspace.
The frontmatter records the current CSS values for both themes. Each
`light-<name>` / `dark-<name>` pair maps to the CSS property `--<name>`, except
`dark-primary-ink`, which is the primary button's explicit dark-theme text color.
The sidecar's eight-step tonal ramps are synthesized preview aids, not additional
application tokens.

### Primary

- **Operational Teal** (`accent`): primary actions, selected navigation, focus,
  score fills and small identity accents.
- **Emphasized Teal** (`accent-strong`): primary-action hover fill.
- **Quiet Teal** (`accent-soft`): selected navigation, passed state backgrounds,
  running notices and supporting icon wells.

### State

- **Pass Green** (`good`): passed labels, gate checks and local indicators.
- **Finding Red** (`bad`, `bad-soft`): failed states, errors and security findings.
- **Caution Amber** (`amber`): the hallucination proxy bar and attention summaries.

State colors are semantic additions to the single teal accent, not a second brand
palette. Status pills contain text; gate results add accessible passed/failed text
alongside their icon and value. Cancelled status retains neutral styling.

### Neutral

- **Workspace Ground** (`bg`), **Panel Surface** (`surface`) and **Rail Surface**
  (`rail`) separate the canvas, panels and persistent navigation.
- **Hover Surface** (`surface-hover`) supports row hover, tracks and neutral states.
- **Primary Ink** (`ink`), **Supporting Ink** (`muted`) and **Placeholder Ink**
  (`subtle`) establish text hierarchy.
- **Boundary** (`line`) marks panel edges, dividers and field strokes.
- **Field Surface** (`input`) distinguishes editable controls, especially in dark
  appearance. **Dark Action Ink** (`dark-primary-ink`) keeps filled teal actions
  consistent with the source's dark-theme treatment.

**The State Evidence Rule.** Pair semantic color with a label, value or accessible
state description; color alone must not carry the result.

Theme initialization uses the saved `sentinel-theme` preference when present,
otherwise it samples the system appearance. The effect immediately persists that
initial choice; the implementation does not continuously follow later system
appearance changes. The appearance action switches between the two themes.

## Typography

**Display Font:** No separate display face.
**Body Font:** Self-hosted Inter Variable (with Inter and sans-serif fallbacks),
imported from `@fontsource-variable/inter` by the stylesheet.
**Label/Mono Font:** Interface labels use Inter. Code uses the system monospace
stack in the frontmatter; JSON editors use `ui-monospace, monospace`.

**Character:** Compact and precise, with moderate weight changes for hierarchy.
Values remain in Inter with tabular numerals rather than becoming code-styled.

### Hierarchy

- **Headline:** the frontmatter headline role serves page headings; it reduces
  to (26px) at viewport widths up to (980px).
- **Title:** the title role serves panel headings; panel titles reduce to (13px)
  at widths up to (980px).
- **Body:** the body role describes recurring page descriptions and supporting
  paragraphs. It is not a root font-size override; paragraph sizes are assigned
  by their containing component. Evidence uses (11px) text and (1.65) line-height;
  longer notes are constrained to (72ch).
- **Label / Control:** form labels use the label role, while buttons use the
  control role. Navigation uses its own slightly larger role. Tables use (10px)
  body text and (9px) headers; compact metadata and status labels reach (9px).
- **Numeric:** performance figures use the numeric role, reducing to (20px) at
  widths up to (760px). Other numeric cells retain their component's text size
  and use tabular figures without wrapping.
- **Code:** the code role covers code and preformatted evidence; compact
  identifiers commonly reduce to (10px).

**The One Interface Voice Rule.** Keep interface text in self-hosted Inter and
reserve monospace for code and identifiers.

## Layout

The desktop shell uses a fixed rail (234px), a header (64px) and a centered main
container with maximum width (1540px). Main padding is (37px 36px 30px). At widths
from (1550px), the main top inset becomes (46px). Repeated spacing values in the
frontmatter are extracted measurements, not an enforced mathematical scale.

Overview panels use two columns in a (1.23:1) ratio with a (20px) gap; result-detail
panels use (1.3:1). The setup form uses `minmax(0, 1.35fr)` and
`minmax(270px, 1fr)` with a (25px) gap. Shared panel content commonly uses the
panel inset; the panel itself does not impose universal internal padding.

- At widths up to (1200px), the rail narrows to (205px), main padding becomes
  (30px 25px), overview/detail gaps become (15px), and performance figures use
  two columns instead of four.
- At widths up to (980px), overview, detail and setup grids become one column;
  form rows and toolbars wrap. Case summaries hide their input excerpt, with the
  full input retained in expanded evidence. Provider environment details wrap
  below the provider description.
- At widths up to (760px), main padding becomes (26px 18px). The rail is hidden
  off canvas until toggled, then opens at its desktop width below the header.
  The closed rail is inert and hidden from accessibility navigation. Evidence
  descriptions become one column, actions wrap and the menu button is exposed.

Run tables keep their columns inside a horizontally scrollable container.
Configuration code scrolls as needed; long errors, evidence text and provider
identifiers can wrap. These are source behaviors awaiting rendered verification.

## Elevation & Depth

Panels and controls are flat at rest: surface tone and one-pixel boundaries carry
their depth. The open narrow-screen rail is the only selector applying a shadow
(`16px 0 40px rgba(0, 0, 0, 0.2)`). The light and dark `--shadow` properties are
declared in the source but are currently unused; they are not active panel tokens.

**The Flat Workspace Rule.** Use boundaries and surface tone for ordinary panels;
reserve the implemented cast shadow for the open narrow-screen rail.

## Shapes

Compact tags and counters use the compact radius, small icon controls and search
fields use the small radius, and regular controls and navigation use the control
radius. Notices and the workspace switcher use the notice radius; panels use the
panel radius. All are defined in the frontmatter. Dots remain circular, the gate
symbol has an (8px) radius and the empty-state icon well has a (12px) radius.
Shared outlines and dividers are (1px); focus outlines are a separate state.

## Components

### Buttons

Compact and direct, with icons supporting explicit action labels.

- **Primary:** teal fill with light text in light appearance and dark action ink
  in dark appearance. The frontmatter defines shape, type and padding; controls
  have a minimum height of (36px). Hover uses emphasized teal.
- **Secondary:** panel fill and boundary stroke, changing to hover surface.
- **Text action:** teal text (10px, weight 550), (4px 0) padding and (1.5)
  line-height; hover adds an underline with a (4px) offset.
- **Icon control:** a (30px) square, small-radius button in supporting ink; hover
  changes the fill and restores primary ink. It carries an accessible name.
- **Focus / Disabled:** keyboard focus uses an accent outline (2px) with (4px)
  offset. Disabled buttons use (0.5) opacity and a not-allowed cursor. No custom
  pressed transform or hover transition is defined.

### Chips

Quiet metadata tags use a boundary stroke, supporting ink, compact corners,
(4px 6px) padding and (9px, weight 450) type. Passed and failed status pills use
their semantic fill and text colors, a small dot, an explicit status label,
(5px 7px) padding and the small radius. Cancelled status is neutral. These are
read-only labels, not selectable filters.

### Cards / Containers

Panels use panel surfaces, the panel radius and a single boundary stroke, with
overflow clipped. Title rows use (20px 22px 17px) padding; body padding varies by
content. Headers, footers and table rows separate with boundary lines rather than
additional shadows. Empty states center an icon, text and a concrete action.

### Inputs / Fields

Native fields use field surfaces, primary ink, boundary strokes and the control
radius. Their base padding is (10px 12px), selects reserve additional arrow room
and textareas resize vertically. Placeholders use placeholder ink. Native
validation is retained; source-defined form errors use finding text or the error
banner, without an invented per-field error border.

Search is a compact wrapper with small corners, a boundary stroke and (7px 9px)
padding. Its focus-within outline is (2px) with (2px) offset; the inner input's
outline is suppressed in favor of the wrapper. Other native fields use the shared
keyboard focus outline. Source does not define a custom disabled field treatment.

### Navigation

Rail navigation uses icons, the navigation type role and muted labels. Hover uses
the hover surface and primary ink; the current destination uses quiet teal and
teal text and exposes `aria-current="page"`. New-run and result pages retain the
Evaluations selection. At the narrow breakpoint, the header toggle exposes its
expanded state and controls the rail.

Result sections and run filters are button groups with `aria-pressed`, styled as
underlined choices: selected items gain an accent bottom border and stronger ink.
They do not declare tab-list semantics. On smaller layouts their row can scroll.

### Measurements and evidence

Score bars use a (6px) track, (2px) corners and an accent fill at (0.8) opacity;
the hallucination proxy uses amber. Width reflects the score clamped to the
supported range. Each track has a named meter role and a visible numeric value;
missing values remain explicitly unavailable rather than becoming invented data.

Case evidence and datasets use native expandable details. A case summary leads to
the input, reference, observed response, retrieved evidence, tool permissions,
findings and per-case values. Full evidence wraps, and the open case chevron
rotates by (90deg). A skip link appears on focus. Errors use an alert; the running
banner and initial loading state use status announcements.

The only implemented continuous motion is a loader rotation (1s, linear,
infinite). Reduced-motion preference disables animations and transitions and
restores automatic scrolling. Hover, theme and rail changes have no authored
transition duration.

## Do's and Don'ts

### Do:

- **Do** preserve the compact neutral workspace, teal accent and both themes.
- **Do** keep interface typography self-hosted and numeric values aligned.
- **Do** pair state color with visible or accessible text and retain full evidence.
- **Do** preserve keyboard focus, native controls and reduced-motion behavior.
- **Do** identify recorded examples and heuristic scores where they are shown.

### Don't:

- **Don't** add decorative charts or fabricate histories and performance values.
- **Don't** apply the unused shadow properties to ordinary panels without a design decision.
- **Don't** replace evidence with color-only status or hide complete content behind truncation.
- **Don't** treat this source documentation or resolved source fixes as rendered visual approval.
